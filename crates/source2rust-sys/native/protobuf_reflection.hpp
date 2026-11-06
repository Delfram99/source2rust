#pragma once

#include <google/protobuf/descriptor.pb.h>
#include <google/protobuf/message.h>
#include <google/protobuf/io/coded_stream.h>
#include <google/protobuf/wire_format_lite.h>
#include <climits>
#include <memory>
#include <string_view>

namespace source2rust::protobuf
{
class Mutation
{
public:
    explicit Mutation(google::protobuf::Message& message, bool stage = true) : m_Message(message)
    {
        if (stage && message.GetDescriptor()->file()->pool() != google::protobuf::DescriptorPool::generated_pool())
        {
            m_Copy.reset(message.New());
            m_Copy->MergeFrom(message);
        }
    }

    google::protobuf::Message& Get() const
    {
        return m_Copy ? *m_Copy : m_Message;
    }

    void Commit()
    {
        if (m_Copy)
        {
            // Virtual calls keep allocations, defaults and Arena cleanup in the owner's runtime.
            m_Message.Clear();
            m_Message.MergeFrom(*m_Copy);
        }
    }

private:
    google::protobuf::Message& m_Message;
    std::unique_ptr<google::protobuf::Message> m_Copy;
};

enum class StringEdit
{
    Set,
    Clear,
    Remove
};

inline bool EditString(google::protobuf::Message& message, const google::protobuf::FieldDescriptor* field, int index, StringEdit edit, std::string_view value = {})
{
    const auto* reflection = message.GetReflection();
    if (message.GetDescriptor()->file()->pool() == google::protobuf::DescriptorPool::generated_pool())
    {
        if (edit == StringEdit::Clear)
            reflection->ClearField(&message, field);
        else if (edit == StringEdit::Remove)
        {
            const int count = reflection->FieldSize(message, field);
            for (int i = index; i + 1 < count; ++i)
                reflection->SwapElements(&message, field, i, i + 1);
            reflection->RemoveLast(&message, field);
        }
        else if (!field->is_repeated())
            reflection->SetString(&message, field, std::string(value));
        else if (index == reflection->FieldSize(message, field))
            reflection->AddString(&message, field, std::string(value));
        else
            reflection->SetRepeatedString(&message, field, index, std::string(value));
        return true;
    }

    // Parsing in the owner's runtime also keeps empty C++ strings and their storage local.
    using google::protobuf::internal::WireFormatLite;
    using google::protobuf::io::CodedInputStream;
    using google::protobuf::io::CodedOutputStream;
    if (value.size() > INT_MAX)
        return false;
    const auto target = WireFormatLite::MakeTag(field->number(), WireFormatLite::WIRETYPE_LENGTH_DELIMITED);
    std::string output;
    int occurrence = 0;
    bool written = false;
    auto append = [&]
    {
        uint8_t header[10];
        auto* end = CodedOutputStream::WriteTagToArray(target, header);
        end = CodedOutputStream::WriteVarint32ToArray(static_cast<uint32_t>(value.size()), end);
        output.append(reinterpret_cast<const char*>(header), end - header);
        if (!value.empty())
            output.append(value.data(), value.size());
        written = true;
    };
    // Merge only the supplied field. An empty proto3 singular string has no presence.
    const bool merge = edit == StringEdit::Set && (field->is_repeated() ? index == reflection->FieldSize(message, field) : field->has_presence() || !value.empty());
    if (merge)
        append();
    else
    {
        std::string input;
        if (!message.SerializePartialToString(&input) || input.size() > INT_MAX)
            return false;
        CodedInputStream reader(reinterpret_cast<const uint8_t*>(input.data()), static_cast<int>(input.size()));
        while (reader.CurrentPosition() < static_cast<int>(input.size()))
        {
            const int start = reader.CurrentPosition();
            const auto tag = reader.ReadTag();
            if (!tag || !WireFormatLite::SkipField(&reader, tag))
                return false;
            if (tag == target && (edit == StringEdit::Clear || !field->is_repeated() || occurrence++ == index))
            {
                if (edit == StringEdit::Set && !written)
                    append();
            }
            else
                output.append(input, start, reader.CurrentPosition() - start);
        }
        if (edit == StringEdit::Set && !written)
            append();
    }
    if (output.size() > INT_MAX)
        return false;

    std::unique_ptr<google::protobuf::Message> replacement(message.New());
    if (!replacement->ParsePartialFromArray(output.data(), static_cast<int>(output.size())))
        return false;
    if (!merge)
        message.Clear();
    message.MergeFrom(*replacement);
    return true;
}

template <typename Options>
inline bool CopyOptions(const google::protobuf::Message& source, Options& destination)
{
    if (!source.ByteSizeLong())
    {
        destination.Clear();
        return true;
    }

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
