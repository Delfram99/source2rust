import gzip
import json
from pathlib import Path
import unittest

from build_catalog import compact, display_code, family, input_digest, parse_header, proto_syntax_fallback, SITE


class ParserTests(unittest.TestCase):
    def test_display_code_keeps_lines_comments_and_literal_spacing(self):
        code = 'pub unsafe fn run(\n        &self,\n        value: i32, // keep this comment on its own line\n    ) -> bool'
        self.assertEqual(display_code(code, 4), 'pub unsafe fn run(\n    &self,\n    value: i32, // keep this comment on its own line\n) -> bool')
        self.assertEqual(display_code('const char* text = "two  spaces";', 4), 'const char* text = "two  spaces";')

    def test_cpp_display_keeps_parameter_layout(self):
        items, _, _ = parse_header(b'class Demo { public:\n    void Send(\n        int slot,\n        const char* text\n    );\n};', 'public/test.h')
        source = next(item['source'] for item in items if item['name'] == 'Demo::Send')
        self.assertEqual(source['code'], 'void Send(\n    int slot,\n    const char* text\n);')
        self.assertEqual(compact(source['code']), source['signature'])

    def test_record_definitions_are_distinguished_from_forward_declarations(self):
        items, _, _ = parse_header(b'class Thing;\nclass Thing { int field; };\nenum State : int;\nenum State : int { READY };', 'public/test.h')
        for name in ['Thing', 'State']:
            sources = [item['source'] for item in items if item['name'] == name]
            self.assertEqual([source['definition'] for source in sources], [False, True])

    def test_methods_fields_overloads_and_local_variables(self):
        items, issues, _ = parse_header(b'''namespace N {
        class Thing { public:
          int Read(int x) const; int Read(float x) const;
          int field; void Run() { int local = 1; }
          using Callback = void (*)(void*);
        }; int Free(int);
        }''', 'public/test.h')
        names = [item['name'] for item in items]
        self.assertEqual(names.count('N::Thing::Read'), 2)
        self.assertIn('N::Thing::field', names)
        self.assertIn('N::Thing::Callback', names)
        self.assertNotIn('N::Thing::local', names)
        self.assertEqual(next(item['kind'] for item in items if item['name'] == 'N::Free'), 'function')
        self.assertFalse(issues)

    def test_abstract_class_and_both_platform_branches(self):
        items, _, _ = parse_header(b'''abstract_class IFoo { public:
        #ifdef _WIN32
          virtual int Windows() = 0;
        #else
          virtual int Linux() = 0;
        #endif
        };''', 'public/test.h')
        by_name = {item['name']: item for item in items}
        self.assertEqual(by_name['IFoo']['kind'], 'class')
        self.assertEqual(by_name['IFoo']['source']['signature'], 'abstract_class IFoo')
        self.assertIn('IFoo::Windows', by_name)
        self.assertIn('IFoo::Linux', by_name)

    def test_non_utf8_header_keeps_declarations(self):
        items, _, encoding = parse_header(b'// Copyright \xa9\nstruct Color { int value; };', 'color.h')
        self.assertEqual(encoding, 'cp1252')
        self.assertIn('Color::value', [item['name'] for item in items])

    def test_class_annotations_do_not_replace_sdk_names(self):
        source = b'''class ALIGN4 Color { public: int r() const; };
        struct ALIGN_N( 16 ) Vector { float x; };
        class TSLIST_HEAD_ALIGN PLATFORM_CLASS Queue { public: void Push(); };
        class SINGLE_INHERITANCE CEntityInstance;
        class NO_VTABLE Service { public: virtual void Run() = 0; };'''
        items, issues, _ = parse_header(source, 'public/annotated.h')
        by_name = {item['name']: item for item in items}
        self.assertFalse(issues)
        self.assertTrue({'Color', 'Color::r', 'Vector::x', 'Queue::Push', 'CEntityInstance', 'Service::Run'} <= by_name.keys())
        self.assertFalse(any(name.startswith(('ALIGN', 'PLATFORM_CLASS', 'TSLIST_HEAD_ALIGN', 'NO_VTABLE')) for name in by_name))
        self.assertEqual(by_name['Color']['source']['signature'], 'class ALIGN4 Color')
        self.assertEqual(by_name['Queue::Push']['source']['line'], 3)

    def test_template_family_and_operator_names(self):
        self.assertEqual(family('::N::Vector<int, float>::Read int ()'), 'N::Vector<int, float>::Read')
        self.assertEqual(family('N::Thing::operator() int ()'), 'N::Thing::operator()')

    def test_proto_recovery_is_marked_as_uncertain(self):
        items = proto_syntax_fallback(b'''package demo;
        // message Fake {}
        message Outer { optional Missing value = 1; enum State { READY = 0; } }
        ''', 'test.proto')
        names = {item['name'] for item in items}
        self.assertEqual(names, {'demo::Outer', 'demo::Outer::value', 'demo::Outer::State', 'demo::Outer::State::READY'})
        self.assertTrue(all(item['source']['parseError'] for item in items))

    def test_input_hash_matches_crlf_policy(self):
        self.assertEqual(input_digest(b'one\r\ntwo'), input_digest(b'one\ntwo'))
        self.assertNotEqual(input_digest(b'\x00\r\n'), input_digest(b'\x00\n'))


class SnapshotTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.database = json.loads(gzip.decompress((SITE / 'data/sys-catalog.json.gz').read_bytes()))
        cls.rows = cls.database['rows']
        cls.by_name = {row['name']: row for row in cls.rows}
        cls.by_id = {row['id']: row for row in cls.rows}

    def test_ids_and_member_links(self):
        self.assertEqual(len(self.by_id), len(self.rows))
        for row in self.rows:
            for member in row['memberIds']:
                self.assertIn(member, self.by_id)
                self.assertEqual(self.by_id[member]['parentId'], row['id'])

    def test_primary_source_prefers_actual_definition(self):
        for row in self.rows:
            if any(source.get('definition') for source in row['sources']):
                self.assertTrue(row['sources'][0].get('definition'), row['name'])
        buffer = self.by_name['CBufferString']
        self.assertEqual(buffer['sources'][0]['file'], 'public/tier0/buffer_string.h')
        self.assertEqual(buffer['category'], 'tier0')

    def test_catalogue_contains_only_sdk_declarations(self):
        tracked = {file['path'] for file in self.database['files']}
        for row in self.rows:
            self.assertTrue(row['sources'], row['name'])
            self.assertTrue(all(source['file'] in tracked for source in row['sources']), row['name'])
            self.assertNotEqual(row['scope'], 'generated', row['name'])
            self.assertFalse(row['name'].startswith('source2rust::'), row['name'])
        self.assertNotIn('adapters', dict(self.database['meta']['categories']))
        self.assertNotIn('generated bindings', dict(self.database['meta']['categories']))

    def test_alignment_macros_are_not_class_names(self):
        self.assertEqual(self.by_name['ALIGN4']['kind'], 'macro')
        self.assertIn('Color::SetColor', self.by_name)
        color = self.by_name['Color']
        self.assertTrue(any(source['file'] == 'public/color.h' and source['signature'] == 'class ALIGN4 Color'
                            for source in color['sources']))

    def test_counts_reconcile(self):
        meta = self.database['meta']
        self.assertEqual(meta['symbols'], len(self.rows))
        self.assertEqual(meta['files'], len(self.database['files']))
        for platform in ['linux', 'windows']:
            self.assertEqual(sum(meta['statusCounts'][platform].values()), len(self.rows))
            for row in self.rows:
                target = row['platforms'][platform]
                if target['status'] in ['mapped', 'type-only', 'partial']:
                    self.assertTrue(target['rust'], row['name'])

    def test_latency_maps_to_readable_api(self):
        row = self.by_name['INetChannelInfo::GetAvgLatency']
        for platform in ['linux', 'windows']:
            paths = {item['path'] for item in row['platforms'][platform]['rust']}
            self.assertIn('source2rust_sys::api::NetChannelInfo::avg_latency', paths)
            self.assertIn('source2rust_sys::raw::net_channel_info::avg_latency', paths)
            self.assertEqual(row['sources'][0]['file'], 'public/inetchannelinfo.h')

    def test_rust_display_code_preserves_signature_and_callback_indentation(self):
        for platform in ['linux', 'windows']:
            row = self.by_name['IAppSystem::IsSingleton']
            hook = next(mapping for mapping in row['platforms'][platform]['rust'] if mapping['path'].endswith('::hook_is_singleton') and mapping['layer'] == 'api')
            self.assertIn('\n    &self,\n', hook['code'])
            self.assertIn('\n    callback:', hook['code'])
            for row in self.rows:
                for mapping in row['platforms'][platform]['rust']:
                    self.assertEqual(compact(mapping['code']), mapping['signature'])

    def test_type_exposure_does_not_claim_full_coverage(self):
        row = self.by_name['IVEngineServer2']
        self.assertEqual(row['kind'], 'class')
        self.assertEqual(row['platforms']['linux']['status'], 'type-only')
        self.assertGreater(len(row['memberIds']), 20)

    def test_safety_exclusion_preserves_reason_and_source(self):
        row = self.by_name['IResourceSystem::QueueFrameUpdateCallback']
        for platform in ['linux', 'windows']:
            target = row['platforms'][platform]
            self.assertEqual(target['status'], 'excluded')
            self.assertTrue(any('cancellation' in item['reason'] for item in target['evidence']))
        self.assertTrue(row['sources'])

    def test_public_sys_surface_survives_import(self):
        root = SITE.parent
        for platform in ['linux', 'windows']:
            coverage = json.loads((root / f'crates/source2rust-sys/coverage/{platform}.json').read_text())
            unmatched = self.database['generatedRows']
            self.assertTrue(all(not row['sources'] for row in unmatched))
            paths = {m['path'] for row in [*self.rows, *unmatched] for m in row['platforms'][platform]['rust']}
            expected = {'source2rust_sys::raw::' + key[3:] for key in coverage['public_api'] if key.startswith('fn ')}
            expected |= {'source2rust_sys::types::' + key[6:] for key in coverage['public_api'] if key.startswith('const ')}
            expected |= {'source2rust_sys::types::' + key[5:] for key in coverage['public_api'] if key.startswith('type ')}
            ergonomic = coverage['ergonomic_api']
            aliases = {key[5:]: native for key, native in ergonomic.items() if key.startswith('type ')}
            for key in ergonomic:
                if ' (const)::' in key or ' (value)::' in key:
                    alias, member = key.split(' (')
                    receiver, name = member.split(')::')
                    wrapper = 'Value' if receiver == 'value' else 'ConstObject'
                    expected.add(f'source2rust_sys::{wrapper}<source2rust_sys::types::{aliases[alias]}>::{name}')
                else:
                    name = key.removeprefix('const ').removeprefix('type ').removeprefix('functions::')
                    expected.add(f'source2rust_sys::api::{name}')
            self.assertFalse(expected - paths, list(expected - paths)[:10])

    def test_native_layout_and_method_receiver_are_target_specific(self):
        mutex = self.by_name['CAtomicMutex']
        method = self.by_name['CEntityHandle::IsValid']
        for platform, size, align in [('linux', 16, 8), ('windows', 12, 4)]:
            storage = next(m for m in mutex['platforms'][platform]['rust'] if m['layer'] == 'types')
            self.assertEqual(storage['layout'], {'size': size, 'align': align})
            methods = [m for m in method['platforms'][platform]['rust'] if m['path'].endswith('::is_valid') and m['layer'] == 'api']
            self.assertEqual({m['receiver'] for m in methods}, {'const', 'mutable', 'value'})
            self.assertEqual(len({m['path'] for m in methods}), 3)

    def test_every_tracked_header_and_proto_has_file_record(self):
        files = [file for file in self.database['files'] if file.get('indexed')]
        self.assertEqual(len(files), self.database['meta']['headerFiles'] + self.database['meta']['protoFiles'])
        self.assertTrue(all(file.get('sha256') for file in files))


if __name__ == '__main__':
    unittest.main()
