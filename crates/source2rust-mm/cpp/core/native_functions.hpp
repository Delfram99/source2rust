#pragma once

#include "rust_abi.hpp"

#include <cstddef>

namespace source2rust::native_functions
{
void Initialize();
void CollectRetired();
bool Dispatching();
void Shutdown();

uint64_t Create(void* address, const RSNativeType* arguments, std::size_t count, RSNativeType result);
uint64_t CreateVirtual(void** vtable, std::size_t index, void* instance, const RSNativeType* arguments, std::size_t count, RSNativeType result);
void Close(uint64_t handle);
bool Invoke(uint64_t handle, const RSNativeValue* arguments, RSNativeValue* result, bool bypass);
uint64_t Hook(uint64_t handle, bool post, void* data, RSNativeHookCallback callback, RSNativeHookDrop release);
bool Unhook(uint64_t id);
void ClearPlugin(uintptr_t owner);
}  // namespace source2rust::native_functions
