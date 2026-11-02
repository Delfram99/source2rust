"""Validate the built Windows SDK extension without starting a game server.

The fake host/ICvar objects exercise only callback registration and lifecycle.
No engine objects or hand-written engine layout are used.
"""
import argparse
import ctypes as c
import functools
import json
import os
import pathlib
import re
import sys
if sys.platform != 'win32':
    raise SystemExit('This loader regression test requires Windows.')
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--game-bin', required=True, type=pathlib.Path, help='CS2 game/bin/win64 containing tier0.dll')
parser.add_argument('--cycles', type=int, default=5)
args = parser.parse_args()
if not 1 <= args.cycles <= 50:
    parser.error('--cycles must be between 1 and 50')
root = pathlib.Path(__file__).resolve().parents[3]
failures = []

def checked(prototype):

    def wrap(function):

        @functools.wraps(function)
        def entry(*values):
            try:
                return function(*values)
            except BaseException as error:
                failures.append(f'{function.__name__}: {error!r}')
                return 0
        return prototype(entry)
    return wrap
report = json.loads((root / 'crates/source2rust-sys/coverage/windows.json').read_text())
sdk_path = str(root / 'target/release/source2rust_sys_extension.dll')
header = max((root / 'target/release/build').glob('source2rust-sys-extension-*/out/generated/sdk_abi.hpp'), key=lambda p: p.stat().st_mtime).read_text()
abi = re.search('S2R_SDK_ABI "([^"]+)"', header).group(1).encode()
Pointer = c.c_void_p
U64 = c.c_uint64
Bool = c.c_bool
U32 = c.c_uint32
Function = c.CFUNCTYPE
getglobal_type = Function(Pointer, c.c_char_p)
active_type = Function(c.c_size_t)
can_type = Function(Bool, c.c_size_t)
invoke_type = Function(None, c.c_size_t, Pointer, Pointer)

class Context(c.Structure):
    _fields_ = [('active', active_type), ('can_register', can_type), ('invoke', invoke_type)]
owner = 7

@checked(active_type)
def active():
    return owner

@checked(can_type)
def can_register(value):
    return value == 7

@checked(invoke_type)
def invoke(value, callback, data):
    assert value == 7
    Function(None, Pointer)(callback)(data)
context = Context(active, can_register, invoke)

@checked(getglobal_type)
def get_global(name):
    return c.addressof(context) if name == b'S2RNativePluginContextApi' else None

class Engine(c.Structure):
    _fields_ = [('abi', c.c_char_p), ('get_global', getglobal_type)]
engine = Engine(abi, get_global)
getinterface_type = Function(Pointer, c.c_char_p, c.c_int32)

@checked(getinterface_type)
def get_interface(name, version):
    return c.addressof(engine) if name == b'S2RNativeEngineApi001' and version == 1 else None
messages = []

@checked(Function(None, U32, c.c_char_p))
def log(level, message):
    messages.append(message.decode())

class Host(c.Structure):
    _fields_ = [('version', c.c_int32), ('get_interface', getinterface_type), ('log', type(log))]
host = Host(1, get_interface, log)

class Extension(c.Structure):
    _fields_ = [('size', U32), ('version', U32), ('load', Pointer), ('unload', Pointer), ('get_interface', Pointer), ('busy', Pointer), ('clear', Pointer)]
kernel = c.WinDLL('kernel32', use_last_error=True)
kernel.LoadLibraryExW.argtypes = [c.c_wchar_p, Pointer, U32]
kernel.LoadLibraryExW.restype = Pointer
kernel.GetProcAddress.argtypes = [Pointer, c.c_char_p]
kernel.GetProcAddress.restype = Pointer
kernel.FreeLibrary.argtypes = [Pointer]
kernel.FreeLibrary.restype = c.c_int
kernel.GetModuleHandleW.argtypes = [c.c_wchar_p]
kernel.GetModuleHandleW.restype = Pointer
addresses = []
directory = os.add_dll_directory(str(args.game_bin.resolve()))
for iteration in range(args.cycles):
    module = kernel.LoadLibraryExW(sdk_path, None, 4352)
    if not module:
        raise c.WinError(c.get_last_error())
    addresses.append(module)
    api = Function(c.POINTER(Extension), U32)(kernel.GetProcAddress(module, b's2r_extension_entry'))(1).contents
    assert api.version == 1 and api.size >= c.sizeof(Extension)
    assert Function(Bool, c.POINTER(Host))(api.load)(c.byref(host))
    get = Function(Pointer, c.c_char_p)(api.get_interface)
    resolve = Function(Pointer, Pointer)(c.cast(get(b'S2RSdkApi001'), c.POINTER(Pointer))[0])
    status = Function(U32, c.c_char_p, Pointer)(c.cast(get(b'S2RSdkDiagnostics001'), c.POINTER(Pointer))[0])

    def key(name):
        return c.create_string_buffer(bytes.fromhex(report['operation_contracts'][name]))

    def op(name, *args):
        address = resolve(key(name))
        assert address, name
        return Function(Bool, *args)(address)
    net = 'source2rust_sdk_adapters_NetworkObserver_Subscribe'
    assert not resolve(key(net)) and status(net.encode(), key(net)) == 3
    output = c.c_int32()
    assert op('CPlayerSlot_construct_6da88c34', c.c_int32, Pointer)(3, c.byref(output)) and output.value == 3

    def index(name):
        result = U32()
        assert op(name, Pointer)(c.byref(result))
        return result.value
    listeners = []
    released = []
    notified = []
    in_callback = False
    self_cancel = False

    @checked(Function(None, Pointer, Pointer))
    def register(this, listener):
        listeners.append(listener)

    @checked(Function(None, Pointer, Pointer))
    def unregister(this, listener):
        listeners.remove(listener)
    vtable = (Pointer * 512)()
    vtable[index('ICvar_RegisterCreationListeners_virtual_index')] = c.cast(register, Pointer)
    vtable[index('ICvar_RemoveCreationListeners_virtual_index')] = c.cast(unregister, Pointer)
    instance = Pointer(c.addressof(vtable))
    cancel = op('source2rust_sdk_adapters_IConVarListener_Unsubscribe', U64, Pointer)
    token = U64()

    @checked(Function(None, Pointer, Pointer))
    def callback(data, value):
        global in_callback
        in_callback = True
        assert Function(Bool)(api.busy)()
        notified.append(data)
        if self_cancel:
            removed = Bool()
            assert cancel(token.value, c.byref(removed)) and removed.value
            assert not released
        in_callback = False

    @checked(Function(None, Pointer))
    def release(data):
        assert not in_callback and owner == 7
        released.append(data)
    subscribe = op('source2rust_sdk_adapters_IConVarListener_Subscribe', Pointer, Pointer, Pointer, Pointer, Pointer, Pointer)
    assert subscribe(c.byref(instance), Pointer(123), c.cast(callback, Pointer), c.cast(callback, Pointer), c.cast(release, Pointer), c.byref(token))
    assert token.value and len(listeners) == 1
    owner = 8
    removed = Bool()
    assert not cancel(token.value, c.byref(removed)) and (not released)
    owner = 7
    self_cancel = True
    assert op('IConVarListener_OnConVarCreated', Pointer, Pointer)(listeners[0], None)
    assert not listeners and notified == [123] and (released == [123])
    assert cancel(token.value, c.byref(removed)) and (not removed.value)
    assert subscribe(c.byref(instance), Pointer(456), c.cast(callback, Pointer), c.cast(callback, Pointer), c.cast(release, Pointer), c.byref(token))
    Function(None, c.c_size_t)(api.clear)(7)
    assert not listeners and released == [123, 456]
    assert not failures, failures
    assert not Function(Bool)(api.busy)()
    Function(None)(api.unload)()
    assert kernel.FreeLibrary(module)
    assert not kernel.GetModuleHandleW(sdk_path), 'SDK DLL remains mapped'
    print(f'PASS DLL cycle {iteration + 1}: optional services, scalar operation, listener, wrong-owner rejection, self-cancel, plugin cleanup, real unmapping', flush=True)
(root / 'target/extension-lifecycle-windows.json').write_text(json.dumps({'passed': args.cycles, 'failed': 0, 'addresses': addresses, 'logs': messages}, indent=2))
