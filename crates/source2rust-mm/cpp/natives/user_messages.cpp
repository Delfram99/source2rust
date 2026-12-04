#include "user_messages.hpp"

#include "../core/user_messages.hpp"
#include "../core/sdk/protobuf.hpp"
#include <engine2/networkgameserverbase.h>
#include <engine2/serversideclientbase.h>

#include <google/protobuf/text_format.h>
#include <google/protobuf/unknown_field_set.h>

namespace source2rust
{

uint64_t UserMessageCreate(const char* name)
{
    return g_UserMessages.Create(name);
}

uint64_t UserMessageCreateById(int32_t messageId)
{
    return g_UserMessages.CreateById(messageId);
}

bool UserMessageDestroy(uint64_t handle)
{
    return g_UserMessages.Destroy(handle);
}

bool UserMessageSend(uint64_t handle)
{
    return g_UserMessages.Send(handle);
}

const char* UserMessageGetName(uint64_t handle)
{
    auto* message = g_UserMessages.Find(handle);
    return message ? message->type->GetName() : nullptr;
}

const char* UserMessageGetTypeName(uint64_t handle)
{
    auto* message = g_UserMessages.Find(handle);
    const auto* descriptor = message ? message->Proto().GetDescriptor() : nullptr;
    return descriptor ? descriptor->full_name().c_str() : nullptr;
}

int32_t UserMessageGetId(uint64_t handle)
{
    auto* message = g_UserMessages.Find(handle);
    return message ? message->type->GetMessageId() : -1;
}

int32_t UserMessageGetSender(uint64_t handle)
{
    auto* message = g_UserMessages.Find(handle);
    return message ? message->sender : -1;
}

bool UserMessageGetDirectRecipient(uint64_t handle, RSMessageRecipient* output)
{
    auto* message = g_UserMessages.Find(handle);
    if (!message || !message->directClient || !output)
        return false;
    auto* client = message->directClient;
    auto* server = client->GetServer();
    auto* channel = client->GetNetChannel();
    output->steam_id = client->GetClientSteamID().ConvertToUint64();
    output->slot = client->GetPlayerSlot().Get();
    output->connection = channel ? channel->GetSteamNetConnection() : 0;
    output->server_port = server ? server->GetUDPPort() : 0;
    output->is_hltv = server && server->IsHLTV();
    output->is_fake = client->IsFakeClient();
    return true;
}

bool UserMessageGetRecipients(uint64_t handle, uint64_t* output)
{
    auto* message = g_UserMessages.Find(handle);
    if (!message || message->sender >= 0 || message->directClient || !output)
        return false;
    *output = message->recipients;
    return true;
}

bool UserMessageSetRecipients(uint64_t handle, uint64_t recipients)
{
    auto* message = g_UserMessages.Find(handle, true);
    if (!message || message->sender >= 0 || message->directClient)
        return false;
    message->recipients = recipients;
    return true;
}

bool UserMessageGetReliable(uint64_t handle, uint8_t* output)
{
    auto* message = g_UserMessages.Find(handle);
    if (!message || message->sender >= 0 || !output)
        return false;
    const auto buffer = message->buffer == BUF_DEFAULT ? message->type->GetBufType() : message->buffer;
    *output = buffer == BUF_RELIABLE;
    return true;
}

bool UserMessageSetReliable(uint64_t handle, bool reliable)
{
    auto* message = g_UserMessages.Find(handle, true);
    if (!message || message->sender >= 0)
        return false;
    message->buffer = reliable ? BUF_RELIABLE : BUF_UNRELIABLE;
    return true;
}

bool UserMessageHasField(uint64_t handle, const char* field, uint8_t* output)
{
    auto* message = g_UserMessages.Find(handle);
    return message && protobuf::HasField(message->Proto(), field, output);
}

bool UserMessageRead(uint64_t handle, const char* field, int32_t index, RSUserMessageValueType kind, uint8_t* output, uint32_t size)
{
    auto* message = g_UserMessages.Find(handle);
    return message && protobuf::Read(message->Proto(), field, index, kind, output, size);
}

bool UserMessageWrite(uint64_t handle, const char* field, int32_t index, RSUserMessageValueType kind, const uint8_t* input, uint32_t size)
{
    auto* message = g_UserMessages.EditPayload(handle);
    return message && protobuf::Write(message->Proto(), field, index, kind, input, size);
}

bool UserMessageReadString(uint64_t handle, const char* field, int32_t index, uint8_t* output, uint32_t capacity, uint32_t* length)
{
    auto* message = g_UserMessages.Find(handle);
    return message && protobuf::ReadString(message->Proto(), field, index, output, capacity, length);
}

bool UserMessageWriteString(uint64_t handle, const char* field, int32_t index, const uint8_t* input, uint32_t length)
{
    auto* message = g_UserMessages.EditPayload(handle);
    return message && protobuf::WriteString(message->Proto(), field, index, input, length);
}

bool UserMessageRepeatedCount(uint64_t handle, const char* field, int32_t* output)
{
    auto* message = g_UserMessages.Find(handle);
    return message && protobuf::RepeatedCount(message->Proto(), field, output);
}

bool UserMessageRemoveRepeated(uint64_t handle, const char* field, int32_t index)
{
    auto* message = g_UserMessages.EditPayload(handle);
    return message && protobuf::RemoveRepeated(message->Proto(), field, index);
}

bool UserMessageAddMessage(uint64_t handle, const char* field, int32_t* index)
{
    auto* message = g_UserMessages.EditPayload(handle);
    return message && protobuf::AddMessage(message->Proto(), field, index);
}

bool UserMessageClearField(uint64_t handle, const char* field)
{
    auto* message = g_UserMessages.EditPayload(handle);
    return message && protobuf::ClearField(message->Proto(), field);
}

bool UserMessageDebugString(uint64_t handle, uint8_t* output, uint32_t capacity, uint32_t* length)
{
    auto* message = g_UserMessages.Find(handle);
    if (!message)
        return false;

    const auto& proto = message->Proto();
    std::string bytes;
    if (!proto.SerializePartialToString(&bytes))
        return false;

    const auto* descriptor = google::protobuf::DescriptorPool::generated_pool()->FindMessageTypeByName(proto.GetDescriptor()->full_name());
    const auto* prototype = descriptor ? google::protobuf::MessageFactory::generated_factory()->GetPrototype(descriptor) : nullptr;
    if (!prototype)
    {
        google::protobuf::UnknownFieldSet fields;
        std::string text;
        return fields.ParseFromString(bytes) && google::protobuf::TextFormat::PrintUnknownFieldsToString(fields, &text) && protobuf::CopyBytes(text, output, capacity, length);
    }

    std::unique_ptr<google::protobuf::Message> local(prototype->New());
    return local->ParsePartialFromString(bytes) && protobuf::CopyBytes(local->DebugString(), output, capacity, length);
}

bool UserMessageHook(int32_t messageId, int32_t mode, bool incoming, RSUserMessageCallback callback)
{
    return g_UserMessages.Hook(messageId, mode, incoming, callback);
}

bool UserMessageUnhook(int32_t messageId, int32_t mode, bool incoming, RSUserMessageCallback callback)
{
    return g_UserMessages.Unhook(messageId, mode, incoming, callback);
}

void ClearPluginUserMessages(uintptr_t owner)
{
    g_UserMessages.ClearPlugin(owner);
}

}  // namespace source2rust
