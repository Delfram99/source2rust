"""Read a Source2Rust checkout and build the docs snapshot of S2SDK declarations and bundled Sys bindings."""

from __future__ import annotations

import argparse
from collections import Counter, defaultdict
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile
import textwrap

from tree_sitter import Language, Parser
import tree_sitter_cpp
import tree_sitter_rust

SITE = Path(__file__).resolve().parents[2]
CPP = Parser(Language(tree_sitter_cpp.language()))
RUST = Parser(Language(tree_sitter_rust.language()))
HEADER_EXTENSIONS = {'.h', '.hpp', '.hh', '.hxx', '.inl', '.inc'}
RECORDS = {'class_specifier': 'class', 'struct_specifier': 'struct', 'union_specifier': 'union'}


def git(root, *args):
    return subprocess.check_output(['git', '-C', str(root), *args]).decode('utf-8').strip()


def digest(data):
    return hashlib.sha256(data).hexdigest()


def input_digest(data):
    if b'\0' not in data and not data.startswith((b'\xff\xfe', b'\xfe\xff')):
        data = data.replace(b'\r\n', b'\n')
    return digest(data)


def text(node):
    return node.text.decode('utf-8') if node else ''


def compact(value):
    return re.sub(r'\s+', ' ', value).strip()


def display_code(value, column=0):
    return textwrap.dedent(' ' * column + value).strip()


def family(declaration):
    """Generator declarations start with a qualified name (possibly a template)."""
    value = declaration.removeprefix('::')
    operator = re.match(r'^(.*?::operator(?:\(\)|\[\]|[^\s(]+))(?=\s|$)', value)
    if operator:
        return operator.group(1)
    depth = 0
    for i, char in enumerate(value):
        if char == '<' and not value[max(0, i - 8):i].endswith('operator'):
            depth += 1
        elif char == '>' and depth:
            depth -= 1
        elif not depth and (char.isspace() or char == '('):
            return value[:i]
    return value


def declarator_name(node):
    if not node:
        return ''
    if node.type in {'identifier', 'field_identifier', 'type_identifier', 'qualified_identifier',
                     'destructor_name', 'operator_name', 'template_function', 'operator_cast'}:
        return text(node)
    child = node.child_by_field_name('declarator')
    if child:
        return declarator_name(child)
    for child in node.named_children:
        if child.type not in {'parameter_list', 'argument_list', 'type_qualifier', 'attribute_specifier'}:
            name = declarator_name(child)
            if name:
                return name
    return ''


def has_function(node):
    if not node:
        return False
    if node.type == 'function_declarator':
        # A parenthesized pointer is a function-pointer variable, not a method.
        inner = node.child_by_field_name('declarator')
        return not inner or inner.type != 'parenthesized_declarator'
    return has_function(node.child_by_field_name('declarator'))


def in_record(node):
    parent = node.parent
    while parent:
        if parent.type in RECORDS:
            return True
        if parent.type in {'namespace_definition', 'translation_unit'}:
            return False
        parent = parent.parent
    return False


def subsystem(path):
    parts = path.split('/')
    if len(parts) == 1:
        return 'repository root'
    if parts[0] == 'public' and len(parts) > 2:
        return parts[1]
    return {'public': 'engine', 'game': 'game', 'common': 'network',
            'gcsdk': 'game coordinator', 'linux_sdk': 'platform support'}.get(parts[0], parts[0])


def source_scope(path):
    if path.startswith(('thirdparty/', 'linux_sdk/')):
        return 'support'
    if path.startswith(('tests/', 'devtools/')):
        return 'tools'
    return 'sdk'


def parse_header(data, path):
    """Syntax inventory includes inactive preprocessor branches; it is not compilation."""
    encoding = 'utf-8'
    try:
        source = data.decode('utf-8-sig')
    except UnicodeDecodeError:
        source, encoding = data.decode('cp1252', errors='replace'), 'cp1252'
    original_bytes = source.encode('utf-8')
    # S2SDK's platform_compile_base.h defines abstract_class as class (or __declspec(novtable) class).
    # Preserve byte/line positions. This is syntax normalization, never an ABI interpretation.
    source_bytes = re.sub(rb'\babstract_class\b', b'class         ', original_bytes)
    annotations = (rb'(?:ALIGN(?:4|8|16|32)|ALIGN_N\s*\([^()\r\n]*\)|'
                   rb'TSLIST_(?:HEAD|NODE)_ALIGN|PLATFORM_CLASS|DLL_CLASS_(?:IMPORT|EXPORT)|'
                   rb'NO_VTABLE|SINGLE_INHERITANCE)')
    source_bytes = re.sub(rb'(\b(?:class|struct|union)\s+)((?:' + annotations + rb'\s+)+)(?=[A-Za-z_])',
                          lambda match: match[1] + re.sub(rb'[^\r\n]', b' ', match[2]), source_bytes)
    tree = CPP.parse(source_bytes)
    items, issues = [], []

    def add(node, name, kind, scope, access, condition, template=False, signature=None):
        if not name:
            return
        qualified = name if '::' in name else '::'.join([*scope, name])
        signature = signature if signature is not None else original_bytes[node.start_byte:node.end_byte].decode('utf-8')
        items.append({'name': qualified, 'kind': kind, 'source': {
            'file': path, 'line': node.start_point.row + 1,
            'signature': compact(signature), 'code': display_code(signature, node.start_point.column),
            'access': access, 'condition': condition, 'template': template,
            'parseError': node.has_error,
            'definition': node.type in {*RECORDS, 'enum_specifier'} and node.child_by_field_name('body') is not None,
        }})

    def walk(node, scope=(), access='public', condition='', template=False):
        kind = node.type
        if kind in {'comment', 'parameter_list', 'compound_statement', 'initializer_list'}:
            return
        if kind == 'ERROR' or node.is_missing:
            issues.append({'line': node.start_point.row + 1, 'endLine': node.end_point.row + 1,
                           'text': compact(text(node))[:240]})
        if kind in {'preproc_def', 'preproc_function_def'}:
            name = text(node.child_by_field_name('name'))
            add(node, name, 'macro', (), 'public', condition)
            return
        if kind.startswith('preproc_'):
            if kind in {'preproc_include', 'preproc_call'}:
                return
            cond = node.child_by_field_name('condition') or node.child_by_field_name('name')
            directive = text(node).splitlines()[0]
            branch = compact(directive) if kind in {'preproc_if', 'preproc_ifdef', 'preproc_else', 'preproc_elif'} else ''
            # Keep conditions for inspection; no claim about a target is inferred from them.
            next_condition = ' / '.join(x for x in (condition, branch) if x)
            for child in node.named_children:
                if child != cond:
                    walk(child, scope, access, next_condition, template)
            return
        if kind == 'template_declaration':
            for child in node.named_children:
                if child.type != 'template_parameter_list':
                    walk(child, scope, access, condition, True)
            return
        if kind == 'namespace_definition':
            name = text(node.child_by_field_name('name'))
            body = node.child_by_field_name('body')
            if body:
                walk(body, (*scope, name) if name else scope, access, condition, template)
            return
        if kind in RECORDS:
            name = text(node.child_by_field_name('name'))
            body = node.child_by_field_name('body')
            prefix = original_bytes[node.start_byte:body.start_byte if body else node.end_byte].decode('utf-8')
            add(node, name, RECORDS[kind], scope, access, condition, template, prefix)
            if body:
                walk(body, (*scope, name) if name else scope,
                     'private' if kind == 'class_specifier' else 'public', condition, template)
            return
        if kind == 'enum_specifier':
            name = text(node.child_by_field_name('name'))
            body = node.child_by_field_name('body')
            add(node, name, 'enum', scope, access, condition, template,
                original_bytes[node.start_byte:body.start_byte if body else node.end_byte].decode('utf-8'))
            if body:
                # Named enums get their own scope, even for unscoped C++ enumerators.
                walk(body, (*scope, name) if name else scope, access, condition, template)
            return
        if kind == 'enumerator':
            add(node, text(node.child_by_field_name('name')), 'enumerator', scope, access, condition)
            return
        if kind == 'alias_declaration':
            add(node, text(node.child_by_field_name('name')), 'alias', scope, access, condition, template)
            return
        if kind in {'declaration', 'field_declaration', 'function_definition', 'type_definition'}:
            type_node = node.child_by_field_name('type')
            if type_node and type_node.type in {*RECORDS, 'enum_specifier'}:
                walk(type_node, scope, access, condition, template)
            declarators = node.children_by_field_name('declarator')
            for dec in declarators:
                name = declarator_name(dec)
                is_fn = kind == 'function_definition' or has_function(dec)
                entry_kind = 'alias' if kind == 'type_definition' else (
                    'method' if is_fn and in_record(node) else 'function' if is_fn else 'field' if in_record(node) else 'variable')
                body = node.child_by_field_name('body')
                signature = original_bytes[node.start_byte:body.start_byte if body else node.end_byte].decode('utf-8')
                add(node, name, entry_kind, scope, access, condition, template, signature)
            if declarators:
                return
        current_access = access
        for child in node.named_children:
            if child.type == 'access_specifier':
                current_access = text(child)
            else:
                walk(child, scope, current_access, condition, template)

    walk(tree.root_node)
    return items, issues, encoding


def proto_syntax_fallback(data, path):
    """Retain names when a dependency is absent; never treat this as compiler evidence."""
    source = data.decode('utf-8-sig')
    tokens = list(re.finditer(r'//[^\n]*|/\*[\s\S]*?\*/|"(?:\\.|[^"\\])*"|[A-Za-z_][\w.]*|\d+|[^\s]', source))
    tokens = [token for token in tokens if not token.group().startswith(('//', '/*'))]
    scope, stack, statement, items = [], [], [], []

    def add(name, kind, start, end):
        items.append({'name': '::'.join([*scope, name]), 'kind': kind, 'source': {
            'file': path, 'line': source.count('\n', 0, start) + 1,
            'signature': compact(source[start:end]), 'code': display_code(source[start:end]), 'access': 'public', 'condition': '',
            'template': False, 'parseError': True}})

    for token in tokens:
        value = token.group()
        if value == '{':
            words = [t.group() for t in statement]
            if len(words) >= 2 and words[0] in {'message', 'enum', 'service'}:
                kind, name = words[:2]
                add(name, kind, statement[0].start(), token.start())
                stack.append((kind, len(scope)))
                scope.append(name)
            else:
                stack.append(('block', len(scope)))
            statement = []
        elif value == '}':
            if stack:
                _, length = stack.pop()
                scope = scope[:length]
            statement = []
        elif value == ';':
            words = [t.group() for t in statement]
            if words and words[0] == 'package':
                scope = words[1].split('.')
            elif '=' in words and stack:
                index = words.index('=')
                if index > 0 and words[0] not in {'option', 'reserved', 'extensions'}:
                    add(words[index - 1], 'enumerator' if stack[-1][0] == 'enum' else 'proto field',
                        statement[0].start(), token.end())
            statement = []
        else:
            statement.append(token)
    return items


def parse_protos(sdk, paths):
    """Use protoc descriptors, including source locations, rather than guess protobuf syntax."""
    from google.protobuf import descriptor_pb2
    include_dirs = sorted({str((sdk / path).parent) for path in paths if not path.startswith('thirdparty/')})
    protoc = sdk / ('devtools/bin/protoc.exe' if os.name == 'nt' else 'devtools/bin/linux/protoc')
    if not protoc.is_file():
        raise ValueError(f'The pinned SDK protoc is missing: {protoc}')
    result, issues = [], {}
    with tempfile.TemporaryDirectory(prefix='rs-catalog-proto-') as temp:
        output = Path(temp) / 'schemas.pb'
        for path in paths:
            absolute = sdk / path
            ancestors = [str(parent) for parent in absolute.parents if parent != sdk.parent and sdk in parent.parents]
            default_src = str(sdk / 'thirdparty/protobuf-3.21.8/src')
            local_dirs = list(dict.fromkeys([*ancestors, str(absolute.parent), str(sdk), default_src, *include_dirs]))
            command = [str(protoc), *[f'-I{x}' for x in local_dirs],
                       '--include_source_info', f'--descriptor_set_out={output}', str(sdk / path)]
            proc = subprocess.run(command, capture_output=True, text=True)
            if proc.returncode:
                issues[path] = proc.stderr.strip().replace(str(sdk), 'S2SDK').replace(str(sdk).replace('\\', '/'), 'S2SDK')
                result.extend(proto_syntax_fallback(absolute.read_bytes(), path))
                continue
            descriptor_set = descriptor_pb2.FileDescriptorSet.FromString(output.read_bytes())
            file = descriptor_set.file[-1]
            locations = {tuple(loc.path): loc.span for loc in file.source_code_info.location}
            source_lines = (sdk / path).read_text(encoding='utf-8-sig').splitlines()

            def add(name, kind, location):
                span = locations.get(tuple(location), [0])
                line = span[0]
                result.append({'name': name, 'kind': kind, 'source': {
                    'file': path, 'line': line + 1, 'signature': source_lines[line].strip(),
                    'access': 'public', 'condition': '', 'template': False, 'parseError': False}})

            def enum(value, scope, loc):
                name = '::'.join([*scope, value.name])
                add(name, 'enum', loc)
                for i, member in enumerate(value.value):
                    add(name + '::' + member.name, 'enumerator', [*loc, 2, i])

            def message(value, scope, loc):
                if value.options.map_entry:
                    return
                name = '::'.join([*scope, value.name])
                add(name, 'message', loc)
                for i, field in enumerate(value.field):
                    add(name + '::' + field.name, 'proto field', [*loc, 2, i])
                for i, nested in enumerate(value.nested_type):
                    message(nested, [*scope, value.name], [*loc, 3, i])
                for i, nested in enumerate(value.enum_type):
                    enum(nested, [*scope, value.name], [*loc, 4, i])
                for i, oneof in enumerate(value.oneof_decl):
                    add(name + '::' + oneof.name, 'oneof', [*loc, 8, i])
                for i, extension in enumerate(value.extension):
                    add(name + '::' + extension.name, 'proto extension', [*loc, 6, i])

            scope = tuple(file.package.split('.')) if file.package else ()
            for i, value in enumerate(file.message_type):
                message(value, scope, [4, i])
            for i, value in enumerate(file.enum_type):
                enum(value, scope, [5, i])
            for i, value in enumerate(file.extension):
                add('::'.join([*scope, value.name]), 'proto extension', [7, i])
            for i, value in enumerate(file.service):
                add('::'.join([*scope, value.name]), 'service', [6, i])
                for j, method in enumerate(value.method):
                    add('::'.join([*scope, value.name, method.name]), 'rpc', [6, i, 2, j])
    return result, issues


def rust_mappings(root, platform):
    base = root / 'crates/source2rust-sys/src/generated' / platform
    aliases, records = {}, []
    api_source = (base / 'api.rs').read_text(encoding='utf-8')
    for native, alias in re.findall(r'/// C\+\+: `([^`]+)`\. Non-owning view;[^\n]*\n(?:#\[[^\n]*\]\n)*pub type (\w+)', api_source):
        aliases[native] = alias
    for alias, native in re.findall(r"pub type (\w+)<'sdk>\s*=\s*crate::Object<'sdk, types::(\w+)>;", api_source):
        aliases[native] = alias

    for layer in ['types', 'raw', 'api']:
        data = (base / f'{layer}.rs').read_bytes()
        tree = RUST.parse(data)
        if tree.root_node.has_error:
            raise ValueError(f'Cannot parse generated Rust: {platform}/{layer}.rs')

        def walk(node, module='', receiver='', native_receiver=''):
            docs = []
            for child in node.named_children:
                kind = child.type
                if kind == 'line_comment':
                    docs.append(text(child))
                    continue
                if kind == 'attribute_item':
                    continue
                doc = '\n'.join(docs)
                docs = []
                if kind == 'mod_item':
                    body = child.child_by_field_name('body')
                    if body:
                        walk(body, text(child.child_by_field_name('name')), receiver, native_receiver)
                elif kind == 'impl_item':
                    ty = text(child.child_by_field_name('type'))
                    native = re.search(r'types::(\w+)', ty)
                    owner = native.group(1) if native else ''
                    body = child.child_by_field_name('body')
                    if body:
                        wrapper = ty.partition('::')[2].partition('<')[0]
                        receiver_kind = {'ConstObject': 'const', 'Object': 'mutable', 'Value': 'value'}[wrapper]
                        walk(body, aliases.get(owner, owner), receiver_kind, owner)
                elif kind in {'function_item', 'struct_item', 'type_item', 'const_item'}:
                    name = text(child.child_by_field_name('name'))
                    if not name or not text(child).startswith('pub '):
                        continue
                    path = '::'.join(['source2rust_sys', layer, *([module] if module else []), name])
                    if receiver in ('const', 'value'):
                        wrapper = 'ConstObject' if receiver == 'const' else 'Value'
                        path = f'source2rust_sys::{wrapper}<source2rust_sys::types::{native_receiver}>::{name}'
                    origins = re.findall(r'/// SDK: `([^`]+)`', doc)
                    cpp = re.findall(r'(?:C\+\+: |C\+\+ )`([^`]+)`', doc)
                    if layer == 'raw':
                        cpp = re.findall(r'^/// `([^`]+)`', doc, re.M)
                    if not origins:
                        origins = [family(x) for x in cpp]
                    if layer == 'types' and kind == 'const_item':
                        origins = [name]
                    if layer == 'types' and kind == 'type_item' and not origins:
                        origins = [name]
                    body = child.child_by_field_name('body')
                    signature = child.text[:body.start_byte-child.start_byte].decode() if body else text(child)
                    records.append({'path': path, 'layer': layer, 'name': name,
                                    'origins': origins, 'declarations': cpp,
                                    'signature': compact(signature), 'code': display_code(signature, child.start_point.column), 'receiver': receiver,
                                    'file': f'crates/source2rust-sys/src/generated/{platform}/{layer}.rs',
                                    'line': child.start_point.row+1})
        walk(tree.root_node)
    return records


def build(root, output):
    sdk = root / 'external/s2sdk'
    revision = git(sdk, 'rev-parse', 'HEAD')
    tracked = git(sdk, 'ls-files', '-z').split('\0')
    tracked = [p for p in tracked if p]
    files, rows = [], {}

    def row(name, kind='operation'):
        # A symbol family groups declarations/overloads; their exact signatures stay in details.
        if name not in rows:
            rows[name] = {'id': digest(name.encode())[:16], 'name': name, 'kind': kind,
                          'sources': [], 'platforms': {p: {'evidence': [], 'rust': []} for p in ['linux', 'windows']}}
        elif rows[name]['kind'] == 'operation' and kind != 'operation':
            rows[name]['kind'] = kind
        return rows[name]

    def ingest(items):
        for item in items:
            record = row(item['name'], item['kind'])
            if item['source'] not in record['sources']:
                record['sources'].append(item['source'])

    headers = [p for p in tracked if Path(p).suffix.lower() in HEADER_EXTENSIONS]
    protos = [p for p in tracked if p.endswith('.proto')]
    for path in tracked:
        absolute = sdk / path
        if not absolute.is_file():
            continue
        info = {'path': path, 'size': absolute.stat().st_size, 'category': subsystem(path),
                'format': Path(path).suffix.lower().lstrip('.') or 'file', 'issues': [], 'symbols': 0}
        if path in headers:
            data = absolute.read_bytes()
            items, issues, encoding = parse_header(data, path)
            ingest(items)
            info.update({'issues': issues, 'symbols': len({x['name'] for x in items}),
                         'sha256': digest(data), 'encoding': encoding, 'indexed': True})
        elif path in protos:
            info.update({'sha256': digest(absolute.read_bytes()), 'indexed': True})
        files.append(info)
    print(f'Indexed {len(headers)} C++ declaration files', flush=True)
    proto_items, proto_issues = parse_protos(sdk, protos)
    ingest(proto_items)
    for info in files:
        if info['path'] in protos:
            info['symbols'] = sum(1 for x in proto_items if x['source']['file'] == info['path'])
            if info['path'] in proto_issues:
                info['issues'] = [{'line': 1, 'text': proto_issues[info['path']]}]
    print(f'Indexed {len(protos)} protobuf schemas; {len(proto_issues)} compiler failures', flush=True)
    sdk_names = set(rows)

    # Exact normalized identifier matches only; ambiguous leaf names are never assigned.
    normalized = defaultdict(set)
    for name in rows:
        normalized[name.replace('::', '_')].add(name)
        if rows[name]['kind'] == 'enumerator':
            normalized[name.split('::')[-1]].add(name)

    reports, checksums = {}, {}
    for platform in ['linux', 'windows']:
        coverage_path = root / f'crates/source2rust-sys/coverage/{platform}.json'
        report = json.loads(coverage_path.read_text())
        if report['sdk_revision'] != revision:
            raise ValueError(f'{platform} coverage is stale: regenerate Sys before refreshing this catalogue')
        config = root / 'crates/source2rust-sys/bindings.json'
        if input_digest(config.read_bytes()) != report['config_hash']:
            raise ValueError(f'{platform} coverage has a stale bindings.json; regenerate Sys first')
        checksums['bindings.json'] = report['config_hash']
        for directory, hashes in [(sdk, report['sdk_inputs']), (root / 'extensions/sdk-cs2/native', report['binding_inputs'])]:
            for relative, expected in hashes.items():
                path = directory / relative
                if not path.is_file() or input_digest(path.read_bytes()) != expected:
                    raise ValueError(f'{platform} coverage input changed: {path}; regenerate bindings first')
        checksums.update({f'native/{name}': value for name, value in report['binding_inputs'].items()})
        reports[platform] = {'operations': report['functions'], 'types': report['types'],
                             'declarations': len(report['declarations']), 'target': report['target']}
        checksums[f'coverage/{platform}.json'] = input_digest(coverage_path.read_bytes())
        for layer in ('types', 'raw', 'api'):
            path = f'src/generated/{platform}/{layer}.rs'
            checksums[path] = input_digest((root / 'crates/source2rust-sys' / path).read_bytes())
        for evidence in report['declarations']:
            name = family(evidence['declaration'])
            row(name)['platforms'][platform]['evidence'].append(evidence)
        mappings = rust_mappings(root, platform)
        for mapping in mappings:
            if mapping['layer'] == 'types' and mapping['signature'].startswith('pub struct '):
                contract = report['public_api']['type ' + mapping['name']]
                layout = re.search(r'; size=Some\((\d+)\); align=Some\((\d+)\)$', contract)
                if layout:
                    mapping['layout'] = {'size': int(layout[1]), 'align': int(layout[2])}
                elif not contract.endswith('; size=None; align=None'):
                    raise ValueError(f'Unrecognized native layout for {mapping["path"]}: {contract}')
            for origin in dict.fromkeys(mapping['origins']):
                origin = origin.removeprefix('::')
                if origin not in rows and len(normalized.get(origin, ())) == 1:
                    origin = next(iter(normalized[origin]))
                kind = 'constant' if mapping['layer'] == 'types' and 'pub const ' in mapping['signature'] else 'operation'
                if 'pub struct ' in mapping['signature'] or 'pub type ' in mapping['signature']:
                    kind = 'type'
                record = row(origin, kind)
                entry = {key: value for key, value in mapping.items() if key not in {'origins', 'name'}}
                if entry not in record['platforms'][platform]['rust']:
                    record['platforms'][platform]['rust'].append(entry)
        # Protobuf descriptor fields have generated accessor names, not C++ data members.
        for record in list(rows.values()):
            if record['kind'] != 'proto field':
                continue
            name = record['name']
            owner, field = name.rsplit('::', 1)
            for prefix in ['', 'set_', 'mutable_', 'add_', 'clear_', 'has_']:
                accessor = rows.get(owner + '::' + prefix + field)
                if accessor and accessor is not record:
                    target = record['platforms'][platform]
                    for key in ['evidence', 'rust']:
                        for entry in accessor['platforms'][platform][key]:
                            if entry not in target[key]:
                                target[key].append(entry)
        print(f'Mapped {platform}: {len(mappings)} public Rust declarations', flush=True)

    for record in rows.values():
        sources = record['sources']
        sources.sort(key=lambda source: (not source.get('definition', False),
                                         source_scope(source['file']) != 'sdk', source['file'], source['line']))
        record['category'] = subsystem(sources[0]['file']) if sources else (
            'adapters' if 'sdk_adapters::' in record['name'] else 'generated bindings')
        record['scope'] = source_scope(sources[0]['file']) if sources else 'generated'
        record['access'] = 'public' if not sources or any(s['access'] == 'public' for s in sources) else sources[0]['access']
        for platform, value in record['platforms'].items():
            evidence_status = {e['status'] for e in value['evidence']}
            if value['rust']:
                if evidence_status & {'unsupported', 'excluded'}:
                    status = 'partial'
                elif record['kind'] in {'class', 'struct', 'union', 'message', 'type'}:
                    status = 'type-only'
                else:
                    status = 'mapped'
            elif 'generated' in evidence_status or 'adapted' in evidence_status:
                status = 'reported'
            elif 'excluded' in evidence_status:
                status = 'excluded'
            elif 'unsupported' in evidence_status:
                status = 'unsupported'
            else:
                status = 'unmapped'
            value['status'] = status
        record['memberIds'] = []

    unmatched = sorted((record for name, record in rows.items() if name not in sdk_names),
                       key=lambda record: record['name'].casefold())
    rows = {name: record for name, record in rows.items() if name in sdk_names}

    for name, record in rows.items():
        if '::' in name:
            parent = rows.get(name.rsplit('::', 1)[0])
            if parent:
                parent['memberIds'].append(record['id'])
                record['parentId'] = parent['id']

    result = sorted(rows.values(), key=lambda r: r['name'].casefold())
    status_counts = {p: dict(Counter(r['platforms'][p]['status'] for r in result)) for p in reports}
    metadata = {
        'schemaVersion': 1, 'generatedAt': git(root, 'log', '-1', '--format=%cI', '--', 'crates/source2rust-sys', 'extensions/sdk-cs2', 'external/s2sdk'),
        'sdkRevision': revision, 'projectRevision': git(root, 'log', '-1', '--format=%H', '--', 'crates/source2rust-sys', 'extensions/sdk-cs2', 'external/s2sdk'),
        'sdkRepository': 'https://github.com/alliedmodders/s2sdk',
        'projectRepository': 'https://github.com/Delfram99/source2rust',
        'files': len(files), 'headerFiles': len(headers), 'protoFiles': len(protos),
        'symbols': len(result), 'sdkSymbols': len(result),
        'unmatchedGeneratedSymbols': len(unmatched),
        'scopeCounts': dict(Counter(r['scope'] for r in result)),
        'filesWithParseNotes': sum(bool(f['issues']) for f in files),
        'protoFailures': len(proto_issues), 'reports': reports, 'statusCounts': status_counts,
        'categories': sorted(Counter(r['category'] for r in result).items()),
        'kinds': sorted(Counter(r['kind'] for r in result).items()),
        'inputs': checksums,
    }
    output.parent.mkdir(parents=True, exist_ok=True)
    snapshot = {'meta': metadata, 'rows': result, 'generatedRows': unmatched, 'files': files}
    data = json.dumps(snapshot, ensure_ascii=False, separators=(',', ':')).encode('utf-8')
    with tempfile.NamedTemporaryFile(dir=output.parent, delete=False) as file:
        temporary = Path(file.name)
        file.write(gzip.compress(data, compresslevel=6, mtime=0))
    try:
        temporary.replace(output)
    finally:
        temporary.unlink(missing_ok=True)
    print(json.dumps({k: metadata[k] for k in ['symbols', 'sdkSymbols', 'files', 'headerFiles', 'protoFiles',
                                              'filesWithParseNotes', 'protoFailures', 'unmatchedGeneratedSymbols', 'statusCounts']}, indent=2))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--root', type=Path, default=SITE.parent, help='Source2Rust checkout')
    parser.add_argument('--output', type=Path, default=SITE / 'data/sys-catalog.json.gz')
    args = parser.parse_args()
    build(args.root.resolve(), args.output.resolve())
