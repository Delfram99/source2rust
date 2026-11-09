#pragma once

#include "protobuf_reflection.hpp"
#include <google/protobuf/message.h>
#include <tier0/utlbuffer.h>
#include <limits>
#include <stdexcept>
#include <unordered_set>
#include <vector>

#ifdef GetMessage
#pragma push_macro("GetMessage")
#undef GetMessage
#define S2R_RESTORE_GET_MESSAGE
#endif

namespace source2rust::sdk_adapters
{
namespace protobuf_detail
{
inline void CheckField(const google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field)
{
    if (!message || !field || field->containing_type() != message->GetDescriptor())
        throw std::invalid_argument("field does not belong to this protobuf message");
    if (!protobuf::PrepareFields(*message) || (field->is_extension() && field->file()->pool() != google::protobuf::DescriptorPool::generated_pool()))
        throw std::invalid_argument("unsupported foreign protobuf reflection schema");
}

inline int CheckValue(const google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field, int type, int index, bool append)
{
    CheckField(message, field);
    if (field->cpp_type() != type)
        throw std::invalid_argument("protobuf field type mismatch");

    if (field->is_repeated())
    {
        const int count = message->GetReflection()->FieldSize(*message, field);
        if (index < 0 || index > count || (index == count && !append))
            throw std::out_of_range("protobuf repeated index");
        return count;
    }
    else if (index != -1)
        throw std::out_of_range("singular protobuf fields require index -1");
    return -1;
}
}  // namespace protobuf_detail

inline const google::protobuf::Descriptor* ProtobufMessage_Descriptor(const google::protobuf::Message* message)
{
    if (!message)
        throw std::invalid_argument("null protobuf message");

    // Field and descriptor handles can outlive this call. Prepare every reachable type
    // before exposing them, without retaining pointers to the caller's descriptor pool.
    std::vector<const google::protobuf::Message*> pending{message};
    std::unordered_set<const google::protobuf::Descriptor*> visited;
    while (!pending.empty())
    {
        const auto* current = pending.back();
        pending.pop_back();
        const auto* descriptor = current->GetDescriptor();
        if (!visited.insert(descriptor).second)
            continue;
        if (!protobuf::PrepareFields(*current))
            throw std::invalid_argument("unsupported foreign protobuf reflection schema");

        auto* factory = current->GetReflection()->GetMessageFactory();
        for (int i = 0; i < descriptor->field_count(); ++i)
        {
            const auto* field = descriptor->field(i);
            if (field->cpp_type() != google::protobuf::FieldDescriptor::CPPTYPE_MESSAGE)
                continue;
            const auto* prototype = factory->GetPrototype(field->message_type());
            if (!prototype)
                throw std::invalid_argument("protobuf message prototype is unavailable");
            pending.push_back(prototype);
        }
    }
    return message->GetDescriptor();
}

inline google::protobuf::Message* ProtobufMessage_New(const google::protobuf::Message* prototype)
{
    return prototype->New();
}

inline void ProtobufMessage_Delete(google::protobuf::Message* message)
{
    delete message;
}

inline size_t ProtobufMessage_ByteSize(const google::protobuf::Message* message)
{
    return message->ByteSizeLong();
}

inline bool ProtobufMessage_Serialize(const google::protobuf::Message* message, void* output, size_t capacity)
{
    return capacity <= static_cast<size_t>((std::numeric_limits<int>::max)()) && (output || !capacity) && message->SerializeToArray(output, static_cast<int>(capacity));
}

inline bool ProtobufMessage_Parse(google::protobuf::Message* message, const void* input, size_t size)
{
    return size <= static_cast<size_t>((std::numeric_limits<int>::max)()) && (input || !size) && message->ParseFromArray(input, static_cast<int>(size));
}

inline void ProtobufMessage_Clear(google::protobuf::Message* message)
{
    message->Clear();
}

inline int ProtobufMessage_Count(const google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field)
{
    protobuf_detail::CheckField(message, field);
    return field->is_repeated() ? message->GetReflection()->FieldSize(*message, field) : message->GetReflection()->HasField(*message, field);
}

inline void ProtobufMessage_ClearField(google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field)
{
    protobuf_detail::CheckField(message, field);
    if (field->cpp_type() == google::protobuf::FieldDescriptor::CPPTYPE_STRING)
    {
        if (!protobuf::EditString(*message, field, -1, protobuf::StringEdit::Clear))
            throw std::invalid_argument("protobuf string field could not be cleared");
        return;
    }

    protobuf::Mutation mutation(*message);
    auto& target = mutation.Get();
    target.GetReflection()->ClearField(&target, field);
    mutation.Commit();
}

#define S2R_PROTOBUF_VALUE(Name, Type, Kind)                                                                                                         \
    inline Type ProtobufMessage_Get##Name(const google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field, int index)       \
    {                                                                                                                                                \
        protobuf_detail::CheckValue(message, field, google::protobuf::FieldDescriptor::CPPTYPE_##Kind, index, false);                                \
        const auto* reflection = message->GetReflection();                                                                                           \
        return field->is_repeated() ? reflection->GetRepeated##Name(*message, field, index) : reflection->Get##Name(*message, field);                \
    }                                                                                                                                                \
    inline void ProtobufMessage_Set##Name(google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field, int index, Type value) \
    {                                                                                                                                                \
        const int count = protobuf_detail::CheckValue(message, field, google::protobuf::FieldDescriptor::CPPTYPE_##Kind, index, true);               \
        const bool stage = field->cpp_type() == google::protobuf::FieldDescriptor::CPPTYPE_ENUM || (field->is_repeated() && index == count);         \
        protobuf::Mutation mutation(*message, stage);                                                                                                \
        message = &mutation.Get();                                                                                                                   \
        const auto* reflection = message->GetReflection();                                                                                           \
        if (!field->is_repeated())                                                                                                                   \
            reflection->Set##Name(message, field, value);                                                                                            \
        else if (index == count)                                                                                                                     \
            reflection->Add##Name(message, field, value);                                                                                            \
        else                                                                                                                                         \
            reflection->SetRepeated##Name(message, field, index, value);                                                                             \
        mutation.Commit();                                                                                                                           \
    }

S2R_PROTOBUF_VALUE(Int32, int32_t, INT32)
S2R_PROTOBUF_VALUE(UInt32, uint32_t, UINT32)
S2R_PROTOBUF_VALUE(Int64, int64_t, INT64)
S2R_PROTOBUF_VALUE(UInt64, uint64_t, UINT64)
S2R_PROTOBUF_VALUE(Float, float, FLOAT)
S2R_PROTOBUF_VALUE(Double, double, DOUBLE)
S2R_PROTOBUF_VALUE(Bool, bool, BOOL)
S2R_PROTOBUF_VALUE(EnumValue, int, ENUM)
#undef S2R_PROTOBUF_VALUE

inline void ProtobufMessage_GetString(const google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field, int index, CUtlBuffer* output)
{
    protobuf_detail::CheckValue(message, field, google::protobuf::FieldDescriptor::CPPTYPE_STRING, index, false);
    const auto* reflection = message->GetReflection();
    std::string scratch;
    const auto& value = field->is_repeated() ? reflection->GetRepeatedStringReference(*message, field, index, &scratch) : reflection->GetStringReference(*message, field, &scratch);
    if (value.size() > static_cast<size_t>((std::numeric_limits<int>::max)()))
        throw std::length_error("protobuf string exceeds CUtlBuffer capacity");
    output->Clear();
    output->Put(value.data(), static_cast<int>(value.size()));
}

inline void ProtobufMessage_SetString(google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field, int index, const char* data, size_t size)
{
    protobuf_detail::CheckValue(message, field, google::protobuf::FieldDescriptor::CPPTYPE_STRING, index, true);
    if (!data && size)
        throw std::invalid_argument("null protobuf string");
    if (!protobuf::EditString(*message, field, index, protobuf::StringEdit::Set, {data ? data : "", size}))
        throw std::invalid_argument("protobuf string field could not be written");
}

inline const google::protobuf::Message* ProtobufMessage_GetMessage(const google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field, int index)
{
    protobuf_detail::CheckValue(message, field, google::protobuf::FieldDescriptor::CPPTYPE_MESSAGE, index, false);
    const auto* reflection = message->GetReflection();
    return field->is_repeated() ? &reflection->GetRepeatedMessage(*message, field, index) : &reflection->GetMessage(*message, field);
}

inline google::protobuf::Message* ProtobufMessage_MutableMessage(google::protobuf::Message* message, const google::protobuf::FieldDescriptor* field, int index)
{
    const int count = protobuf_detail::CheckValue(message, field, google::protobuf::FieldDescriptor::CPPTYPE_MESSAGE, index, true);
    const auto* reflection = message->GetReflection();
    if (!field->is_repeated() && reflection->HasField(*message, field))
        return reflection->MutableMessage(message, field);
    if (field->is_repeated() && index < count)
        return reflection->MutableRepeatedMessage(message, field, index);

    protobuf::Mutation mutation(*message);
    auto& target = mutation.Get();
    if (field->is_repeated())
        target.GetReflection()->AddMessage(&target, field);
    else
        target.GetReflection()->MutableMessage(&target, field);
    mutation.Commit();

    return field->is_repeated() ? reflection->MutableRepeatedMessage(message, field, index) : reflection->MutableMessage(message, field);
}

inline const char* ProtobufDescriptor_Name(const google::protobuf::Descriptor* descriptor)
{
    return descriptor->full_name().c_str();
}

inline int ProtobufDescriptor_FieldCount(const google::protobuf::Descriptor* descriptor)
{
    return descriptor->field_count();
}

inline const google::protobuf::FieldDescriptor* ProtobufDescriptor_Field(const google::protobuf::Descriptor* descriptor, int index)
{
    return index >= 0 && index < descriptor->field_count() ? descriptor->field(index) : nullptr;
}

inline const google::protobuf::FieldDescriptor* ProtobufDescriptor_Find(const google::protobuf::Descriptor* descriptor, const char* name)
{
    return name ? descriptor->FindFieldByName(name) : nullptr;
}

inline const google::protobuf::FieldDescriptor* ProtobufDescriptor_FindNumber(const google::protobuf::Descriptor* descriptor, int number)
{
    return descriptor->FindFieldByNumber(number);
}

inline const char* ProtobufField_Name(const google::protobuf::FieldDescriptor* field)
{
    return field->name().c_str();
}

inline int ProtobufField_Number(const google::protobuf::FieldDescriptor* field)
{
    return field->number();
}

inline int ProtobufField_Type(const google::protobuf::FieldDescriptor* field)
{
    return field->type();
}

inline int ProtobufField_CppType(const google::protobuf::FieldDescriptor* field)
{
    return field->cpp_type();
}

inline bool ProtobufField_Repeated(const google::protobuf::FieldDescriptor* field)
{
    return field->is_repeated();
}

inline const google::protobuf::Descriptor* ProtobufField_MessageType(const google::protobuf::FieldDescriptor* field)
{
    return field->message_type();
}

inline const google::protobuf::EnumDescriptor* ProtobufField_EnumType(const google::protobuf::FieldDescriptor* field)
{
    return field->enum_type();
}

inline int ProtobufEnum_Count(const google::protobuf::EnumDescriptor* descriptor)
{
    return descriptor->value_count();
}

inline const google::protobuf::EnumValueDescriptor* ProtobufEnum_Value(const google::protobuf::EnumDescriptor* descriptor, int index)
{
    return index >= 0 && index < descriptor->value_count() ? descriptor->value(index) : nullptr;
}

inline const char* ProtobufEnumValue_Name(const google::protobuf::EnumValueDescriptor* value)
{
    return value->name().c_str();
}

inline int ProtobufEnumValue_Number(const google::protobuf::EnumValueDescriptor* value)
{
    return value->number();
}
}  // namespace source2rust::sdk_adapters

#ifdef S2R_RESTORE_GET_MESSAGE
#pragma pop_macro("GetMessage")
#undef S2R_RESTORE_GET_MESSAGE
#endif
