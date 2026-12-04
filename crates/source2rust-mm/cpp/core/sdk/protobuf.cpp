#include "protobuf.hpp"
#include "../../../../../extensions/sdk-cs2/native/protobuf_reflection.hpp"

#include <charconv>
#include <cstring>
#include <limits>
#include <type_traits>
#include <utility>

namespace source2rust::protobuf
{
namespace
{
using google::protobuf::FieldDescriptor;
using google::protobuf::Message;

template <typename T>
struct Field
{
    T* message = nullptr;
    const FieldDescriptor* descriptor = nullptr;

    explicit operator bool() const
    {
        return descriptor != nullptr;
    }

    bool Accepts(int32_t index, bool writing = false) const
    {
        if (!descriptor->is_repeated())
            return index == -1;
        return (writing && index == -2) || (index >= 0 && index < message->GetReflection()->FieldSize(*message, descriptor));
    }
};

template <typename T>
Field<T> Find(T& root, const char* path, bool* materialized = nullptr)
{
    if (materialized)
        *materialized = true;
    if (!path || !*path)
        return {};

    T* message = &root;
    std::string_view remaining(path);
    for (;;)
    {
        if (!PrepareFields(*message))
            return {};
        const auto dot = remaining.find('.');
        const auto segment = remaining.substr(0, dot);
        const auto bracket = segment.find('[');
        const auto name = segment.substr(0, bracket);
        const auto* field = message->GetDescriptor()->FindFieldByName(std::string(name));
        if (!field)
            return {};
        if (dot == std::string_view::npos)
            return bracket == std::string_view::npos ? Field<T>{message, field} : Field<T>{};
        if (field->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE)
            return {};

        int index = -1;
        if (bracket != std::string_view::npos)
        {
            if (segment.back() != ']')
                return {};
            const char* first = segment.data() + bracket + 1;
            const char* last = segment.data() + segment.size() - 1;
            const auto parsed = std::from_chars(first, last, index);
            if (parsed.ec != std::errc{} || parsed.ptr != last || index < 0)
                return {};
        }
        if (!Field<T>{message, field}.Accepts(index))
            return {};

        const auto* reflection = message->GetReflection();
        if (materialized && index < 0 && !reflection->HasField(*message, field))
            *materialized = false;
        if constexpr (std::is_const_v<T>)
            message = index < 0 ? &reflection->GetMessage(*message, field) : &reflection->GetRepeatedMessage(*message, field, index);
        else
            message = index < 0 ? reflection->MutableMessage(message, field) : reflection->MutableRepeatedMessage(message, field, index);
        remaining.remove_prefix(dot + 1);
    }
}

Message* MutableParent(Message& root, const char* path, const Field<const Message>& field)
{
    return field.message == &root ? &root : Find(root, path).message;
}

template <typename T>
bool Store(T value, uint8_t* output, uint32_t size)
{
    if (!output || size != sizeof(T))
        return false;
    std::memcpy(output, &value, sizeof(T));
    return true;
}

bool Components(const Message& message, RSUserMessageValueType kind, const FieldDescriptor** fields, int& count)
{
    if (!PrepareFields(message))
        return false;
    const bool color = kind == RSUserMessageValueType::Color;
    count = color ? 4 : kind == RSUserMessageValueType::Vector2D ? 2 : 3;
    const char* names[] = {color ? "r" : "x", color ? "g" : "y", color ? "b" : "z", "a"};
    for (int i = 0; i < count; ++i)
    {
        fields[i] = message.GetDescriptor()->FindFieldByName(names[i]);
        if (!fields[i] || fields[i]->is_repeated() || fields[i]->cpp_type() != (color ? FieldDescriptor::CPPTYPE_INT32 : FieldDescriptor::CPPTYPE_FLOAT))
            return false;
    }
    return true;
}

bool ReadComponents(const Message& message, RSUserMessageValueType kind, uint8_t* output, uint32_t size)
{
    const FieldDescriptor* fields[4];
    int count;
    if (!Components(message, kind, fields, count) || !output || size != count * sizeof(uint32_t))
        return false;
    for (int i = 0; i < count; ++i)
        if (kind == RSUserMessageValueType::Color)
            Store(message.GetReflection()->GetInt32(message, fields[i]), output + i * 4, 4);
        else
            Store(message.GetReflection()->GetFloat(message, fields[i]), output + i * 4, 4);
    return true;
}
}  // namespace

bool Read(const Message& message, const char* path, int32_t index, RSUserMessageValueType kind, uint8_t* output, uint32_t size)
{
    const auto field = Find(message, path);
    if (!field || !field.Accepts(index))
        return false;
    const auto& object = *field.message;
    const auto* descriptor = field.descriptor;
    const auto* reflection = object.GetReflection();

#define READ_VALUE(Kind, Type, Method, CppType)                 \
    case RSUserMessageValueType::Kind:                          \
        if (descriptor->cpp_type() != FieldDescriptor::CppType) \
            return false;                                       \
        return Store<Type>(index < 0 ? reflection->Get##Method(object, descriptor) : reflection->GetRepeated##Method(object, descriptor, index), output, size);

    if (kind == RSUserMessageValueType::Int32 && descriptor->cpp_type() == FieldDescriptor::CPPTYPE_ENUM)
        return Store<int32_t>(index < 0 ? reflection->GetEnumValue(object, descriptor) : reflection->GetRepeatedEnumValue(object, descriptor, index), output, size);

    switch (kind)
    {
        READ_VALUE(Int32, int32_t, Int32, CPPTYPE_INT32)
        READ_VALUE(Int64, int64_t, Int64, CPPTYPE_INT64)
        READ_VALUE(UInt32, uint32_t, UInt32, CPPTYPE_UINT32)
        READ_VALUE(UInt64, uint64_t, UInt64, CPPTYPE_UINT64)
        READ_VALUE(Float32, float, Float, CPPTYPE_FLOAT)
        READ_VALUE(Float64, double, Double, CPPTYPE_DOUBLE)
        READ_VALUE(Bool, uint8_t, Bool, CPPTYPE_BOOL)
        case RSUserMessageValueType::Vector2D:
        case RSUserMessageValueType::Vector:
        case RSUserMessageValueType::QAngle:
        case RSUserMessageValueType::Color:
            if (descriptor->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE)
                return false;
            return ReadComponents(index < 0 ? reflection->GetMessage(object, descriptor) : reflection->GetRepeatedMessage(object, descriptor, index), kind, output, size);
    }
    return false;
#undef READ_VALUE
}

bool Write(Message& root, const char* path, int32_t index, RSUserMessageValueType kind, const uint8_t* input, uint32_t size)
{
    bool materialized;
    const auto field = Find(std::as_const(root), path, &materialized);
    if (!field || !field.Accepts(index, true) || !input)
        return false;
    const auto* descriptor = field.descriptor;
    const auto* reflection = field.message->GetReflection();
    // Enum values are stored as integers; the enum branch validates the value before writing.
    const bool scalar = descriptor->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE && descriptor->cpp_type() != FieldDescriptor::CPPTYPE_STRING;
    Mutation mutation(root, !materialized || index == -2 || !scalar);
    auto& message = mutation.Get();

#define WRITE_VALUE(Kind, Type, Method, CppType)                                        \
    case RSUserMessageValueType::Kind:                                                  \
    {                                                                                   \
        if (descriptor->cpp_type() != FieldDescriptor::CppType || size != sizeof(Type)) \
            return false;                                                               \
        Type value;                                                                     \
        std::memcpy(&value, input, sizeof(value));                                      \
        auto* object = MutableParent(message, path, field);                             \
        if (index == -2)                                                                \
            reflection->Add##Method(object, descriptor, value);                         \
        else if (index == -1)                                                           \
            reflection->Set##Method(object, descriptor, value);                         \
        else                                                                            \
            reflection->SetRepeated##Method(object, descriptor, index, value);          \
        mutation.Commit();                                                              \
        return true;                                                                    \
    }

    if (kind == RSUserMessageValueType::Int32 && descriptor->cpp_type() == FieldDescriptor::CPPTYPE_ENUM)
    {
        if (size != sizeof(int32_t))
            return false;
        int32_t value;
        std::memcpy(&value, input, sizeof(value));
        if (!reflection->SupportsUnknownEnumValues() && !descriptor->enum_type()->FindValueByNumber(value))
            return false;
        auto* object = MutableParent(message, path, field);
        if (index == -2)
            reflection->AddEnumValue(object, descriptor, value);
        else if (index == -1)
            reflection->SetEnumValue(object, descriptor, value);
        else
            reflection->SetRepeatedEnumValue(object, descriptor, index, value);
        mutation.Commit();
        return true;
    }

    switch (kind)
    {
        WRITE_VALUE(Int32, int32_t, Int32, CPPTYPE_INT32)
        WRITE_VALUE(Int64, int64_t, Int64, CPPTYPE_INT64)
        WRITE_VALUE(UInt32, uint32_t, UInt32, CPPTYPE_UINT32)
        WRITE_VALUE(UInt64, uint64_t, UInt64, CPPTYPE_UINT64)
        WRITE_VALUE(Float32, float, Float, CPPTYPE_FLOAT)
        WRITE_VALUE(Float64, double, Double, CPPTYPE_DOUBLE)
        WRITE_VALUE(Bool, uint8_t, Bool, CPPTYPE_BOOL)
        case RSUserMessageValueType::Vector2D:
        case RSUserMessageValueType::Vector:
        case RSUserMessageValueType::QAngle:
        case RSUserMessageValueType::Color:
        {
            if (descriptor->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE)
                return false;
            const auto* prototype = reflection->GetMessageFactory()->GetPrototype(descriptor->message_type());
            const FieldDescriptor* fields[4];
            int count;
            if (!prototype || !Components(*prototype, kind, fields, count) || size != count * sizeof(uint32_t))
                return false;
            auto* object = MutableParent(message, path, field);
            Message* nested = index == -2   ? reflection->AddMessage(object, descriptor)
                              : index == -1 ? reflection->MutableMessage(object, descriptor)
                                            : reflection->MutableRepeatedMessage(object, descriptor, index);
            for (int i = 0; i < count; ++i)
            {
                if (kind == RSUserMessageValueType::Color)
                {
                    int32_t value;
                    std::memcpy(&value, input + i * 4, 4);
                    nested->GetReflection()->SetInt32(nested, fields[i], value);
                }
                else
                {
                    float value;
                    std::memcpy(&value, input + i * 4, 4);
                    nested->GetReflection()->SetFloat(nested, fields[i], value);
                }
            }
            mutation.Commit();
            return true;
        }
    }
    return false;
#undef WRITE_VALUE
}

bool CopyBytes(std::string_view text, uint8_t* output, uint32_t capacity, uint32_t* length)
{
    if (!length || text.size() > (std::numeric_limits<uint32_t>::max)())
        return false;
    *length = static_cast<uint32_t>(text.size());
    if (capacity < text.size() || (!output && !text.empty()))
        return false;
    if (!text.empty())
        std::memcpy(output, text.data(), text.size());
    return true;
}

bool ReadString(const Message& message, const char* path, int32_t index, uint8_t* output, uint32_t capacity, uint32_t* length)
{
    const auto field = Find(message, path);
    if (!field || !field.Accepts(index) || field.descriptor->cpp_type() != FieldDescriptor::CPPTYPE_STRING)
        return false;
    const auto* reflection = field.message->GetReflection();
    std::string scratch;
    const auto& text = index < 0 ? reflection->GetStringReference(*field.message, field.descriptor, &scratch)
                                 : reflection->GetRepeatedStringReference(*field.message, field.descriptor, index, &scratch);
    return CopyBytes(text, output, capacity, length);
}

bool WriteString(Message& root, const char* path, int32_t index, const uint8_t* input, uint32_t length)
{
    bool materialized;
    const auto field = Find(std::as_const(root), path, &materialized);
    if (!field || !field.Accepts(index, true) || field.descriptor->cpp_type() != FieldDescriptor::CPPTYPE_STRING || (!input && length))
        return false;
    Mutation mutation(root, !materialized);
    auto& message = mutation.Get();
    const auto* reflection = field.message->GetReflection();
    auto* object = MutableParent(message, path, field);
    const int position = index == -2 ? reflection->FieldSize(*object, field.descriptor) : index;
    if (!EditString(*object, field.descriptor, position, StringEdit::Set, {input ? reinterpret_cast<const char*>(input) : "", length}))
        return false;
    mutation.Commit();
    return true;
}

bool HasField(const Message& message, const char* path, uint8_t* output)
{
    const auto field = Find(message, path);
    if (!field || !output)
        return false;
    const auto* reflection = field.message->GetReflection();
    *output = field.descriptor->is_repeated() ? reflection->FieldSize(*field.message, field.descriptor) > 0 : reflection->HasField(*field.message, field.descriptor);
    return true;
}

bool RepeatedCount(const Message& message, const char* path, int32_t* output)
{
    const auto field = Find(message, path);
    if (!field || !field.descriptor->is_repeated() || !output)
        return false;
    *output = field.message->GetReflection()->FieldSize(*field.message, field.descriptor);
    return true;
}

bool RemoveRepeated(Message& root, const char* path, int32_t index)
{
    bool materialized;
    const auto field = Find(std::as_const(root), path, &materialized);
    if (!field || index < 0 || !field.Accepts(index))
        return false;
    Mutation mutation(root, !materialized || field.descriptor->cpp_type() != FieldDescriptor::CPPTYPE_STRING);
    auto& message = mutation.Get();
    const auto* reflection = field.message->GetReflection();
    const int count = reflection->FieldSize(*field.message, field.descriptor);
    auto* object = MutableParent(message, path, field);
    if (field.descriptor->cpp_type() == FieldDescriptor::CPPTYPE_STRING)
    {
        if (!EditString(*object, field.descriptor, index, StringEdit::Remove))
            return false;
    }
    else
    {
        for (int i = index; i + 1 < count; ++i)
            reflection->SwapElements(object, field.descriptor, i, i + 1);
        reflection->RemoveLast(object, field.descriptor);
    }
    mutation.Commit();
    return true;
}

bool AddMessage(Message& root, const char* path, int32_t* index)
{
    Mutation mutation(root);
    auto& message = mutation.Get();
    const auto field = Find(std::as_const(message), path);
    if (!field || !field.descriptor->is_repeated() || field.descriptor->cpp_type() != FieldDescriptor::CPPTYPE_MESSAGE || !index)
        return false;
    const auto* reflection = field.message->GetReflection();
    *index = reflection->FieldSize(*field.message, field.descriptor);
    reflection->AddMessage(MutableParent(message, path, field), field.descriptor);
    mutation.Commit();
    return true;
}

bool ClearField(Message& root, const char* path)
{
    bool materialized;
    const auto field = Find(std::as_const(root), path, &materialized);
    if (!field)
        return false;
    const auto* reflection = field.message->GetReflection();
    const bool present = field.descriptor->is_repeated() ? reflection->FieldSize(*field.message, field.descriptor) > 0 : reflection->HasField(*field.message, field.descriptor);
    if (present)
    {
        Mutation mutation(root, !materialized || field.descriptor->cpp_type() != FieldDescriptor::CPPTYPE_STRING);
        auto& message = mutation.Get();
        auto* object = MutableParent(message, path, field);
        if (field.descriptor->cpp_type() == FieldDescriptor::CPPTYPE_STRING)
        {
            if (!EditString(*object, field.descriptor, -1, StringEdit::Clear))
                return false;
        }
        else
            reflection->ClearField(object, field.descriptor);
        mutation.Commit();
    }
    return true;
}

}  // namespace source2rust::protobuf
