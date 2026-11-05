#pragma once

#include <google/protobuf/descriptor.pb.h>
#include <google/protobuf/message.h>

namespace source2rust::protobuf
{
template <typename Options>
inline bool CopyOptions(const google::protobuf::Message& source, Options& destination)
{
    // Generated option objects can have a different C++ layout in the engine.
    // Serialize through Message's virtual implementation before reading local fields.
    std::string bytes;
    return source.SerializeToString(&bytes) && destination.ParseFromString(bytes);
}

inline bool PrepareFields(const google::protobuf::Message& message)
{
    static_assert(GOOGLE_PROTOBUF_VERSION == 3021008, "Review foreign descriptor initialization when updating protobuf");
    const auto* descriptor = message.GetDescriptor();
    if (descriptor->file()->pool() == google::protobuf::DescriptorPool::generated_pool())
        return true;
    const auto* prototype = message.GetReflection()->GetMessageFactory()->GetPrototype(descriptor);
    if (!prototype)
        return false;

    // Foreign descriptor pools must resolve lazy imports in their own protobuf runtime.
    // SpaceUsedLong is virtual; use the empty prototype rather than walking the payload.
    // This implementation skips inactive oneofs and weak fields. MapEntry overrides
    // SpaceUsedLong and does not initialize reflection metadata.
    google::protobuf::MessageOptions messageOptions;
    if (descriptor->real_oneof_decl_count() || !CopyOptions(descriptor->options(), messageOptions) || messageOptions.map_entry())
        return false;
    for (int i = 0; i < descriptor->field_count(); ++i)
    {
        google::protobuf::FieldOptions fieldOptions;
        if (!CopyOptions(descriptor->field(i)->options(), fieldOptions) || fieldOptions.weak())
            return false;
    }
    prototype->SpaceUsedLong();
    for (int i = 0; i < descriptor->field_count(); ++i)
    {
        const auto* field = descriptor->field(i);
        if (field->cpp_type() == google::protobuf::FieldDescriptor::CPPTYPE_MESSAGE &&
            (!CopyOptions(field->message_type()->options(), messageOptions) || messageOptions.map_entry()))
            return false;
    }
    return true;
}
}  // namespace source2rust::protobuf
