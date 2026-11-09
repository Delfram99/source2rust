#pragma once

#include "rust_abi.hpp"

#include <cstddef>

namespace source2rust::native_functions
{
void Initialize();
void CollectRetired();
bool Dispatching();
void Shutdown();

uint64_t Create(void* address, const S2RNativeType* arguments, std::size_t count, S2RNativeType result);
uint64_t CreateVirtual(void** vtable, std::size_t index, void* instance, const S2RNativeType* arguments, std::size_t count, S2RNativeType result);
void Close(uint64_t handle);
bool Invoke(uint64_t handle, const S2RNativeValue* arguments, S2RNativeValue* result, bool bypass);
uint64_t Hook(uint64_t handle, bool post, void* data, S2RNativeHookCallback callback, S2RNativeHookDrop release);
bool Unhook(uint64_t id);
void ClearPlugin(uintptr_t owner);
}  // namespace source2rust::native_functions
