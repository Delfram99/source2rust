#pragma once

#include "rust_abi.hpp"

namespace source2rust
{

uint64_t UserMessageCreate(const char* name);
uint64_t UserMessageCreateById(int32_t messageId);
bool UserMessageDestroy(uint64_t handle);
bool UserMessageSend(uint64_t handle);
const char* UserMessageGetName(uint64_t handle);
const char* UserMessageGetTypeName(uint64_t handle);
int32_t UserMessageGetId(uint64_t handle);
int32_t UserMessageGetSender(uint64_t handle);
bool UserMessageGetDirectRecipient(uint64_t handle, RSMessageRecipient* output);
bool UserMessageGetRecipients(uint64_t handle, uint64_t* output);
bool UserMessageSetRecipients(uint64_t handle, uint64_t recipients);
bool UserMessageGetReliable(uint64_t handle, uint8_t* output);
bool UserMessageSetReliable(uint64_t handle, bool reliable);
bool UserMessageHasField(uint64_t handle, const char* field, uint8_t* output);
bool UserMessageRead(uint64_t handle, const char* field, int32_t index, RSUserMessageValueType kind, uint8_t* output, uint32_t size);
bool UserMessageWrite(uint64_t handle, const char* field, int32_t index, RSUserMessageValueType kind, const uint8_t* input, uint32_t size);
bool UserMessageReadString(uint64_t handle, const char* field, int32_t index, uint8_t* output, uint32_t capacity, uint32_t* length);
bool UserMessageWriteString(uint64_t handle, const char* field, int32_t index, const uint8_t* input, uint32_t length);
bool UserMessageRepeatedCount(uint64_t handle, const char* field, int32_t* output);
bool UserMessageRemoveRepeated(uint64_t handle, const char* field, int32_t index);
bool UserMessageAddMessage(uint64_t handle, const char* field, int32_t* index);
bool UserMessageClearField(uint64_t handle, const char* field);
bool UserMessageDebugString(uint64_t handle, uint8_t* output, uint32_t capacity, uint32_t* length);
bool UserMessageHook(int32_t messageId, int32_t mode, bool incoming, RSUserMessageCallback callback);
bool UserMessageUnhook(int32_t messageId, int32_t mode, bool incoming, RSUserMessageCallback callback);
void ClearPluginUserMessages(uintptr_t owner);

}  // namespace source2rust
