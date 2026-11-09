#include <google/protobuf/descriptor.pb.h>
#include <google/protobuf/message.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdexcept>
#include <vector>

#if defined(OWNER) || defined(CONSUMER)
#include "parent.pb.h"
#include "implicit.pb.h"
#endif

#ifdef _WIN32
#include <windows.h>
#define EXPORT extern "C" __declspec(dllexport)
#else
#include <dlfcn.h>
#define EXPORT extern "C" __attribute__((visibility("default")))
#endif

#if defined(OWNER)
google::protobuf::Arena arena;

EXPORT google::protobuf::Message* create_message(int kind)
{
    if (kind == 6 || kind == 7)
    {
        auto* root = kind == 7 ? google::protobuf::Arena::CreateMessage<Implicit>(&arena) : new Implicit;
        root->set_text("original");
        root->set_blob("original");
        root->set_count(123);
        root->GetReflection()->MutableUnknownFields(root)->AddVarint(100, 777);
        return root;
    }
    if (kind == 1)
    {
        auto* root = new OneofRoot;
        root->mutable_direction()->set_text("original");
        root->GetReflection()->MutableUnknownFields(root)->AddVarint(400, 777);
        return root;
    }
    if (kind == 2)
    {
        auto* root = new MapRoot;
        (*root->mutable_children())["old"].set_text("original");
        root->GetReflection()->MutableUnknownFields(root)->AddVarint(400, 777);
        return root;
    }
    if (kind == 5)
    {
        auto* root = new ExtendedRoot;
        root->SetExtension(label, "original");
        root->GetReflection()->MutableUnknownFields(root)->AddVarint(400, 777);
        return root;
    }
    if (kind == 3)
    {
        auto* options = new ForeignOptions;
        options->set_padding("A different generated C++ layout");
        options->set_weak(true);
        options->set_map_entry(true);
        return options;
    }
    auto* root = kind == 4 ? google::protobuf::Arena::CreateMessage<Root>(&arena) : new Root;
    auto* unknown = root->GetReflection()->MutableUnknownFields(root);
    unknown->AddVarint(100, 777);
    unknown->AddVarint(10, 888);
    unknown->AddGroup(101)->AddLengthDelimited(1, "opaque");
    unknown->AddLengthDelimited(102, "");
    return root;
}

EXPORT bool verify_owner()
{
    return &Child::descriptor()->file()->options() == &google::protobuf::FileOptions::default_instance();
}

EXPORT void destroy_message(google::protobuf::Message* message)
{
    if (message->GetArena())
        arena.Reset();
    else
        delete message;
}

EXPORT bool verify_message(const google::protobuf::Message* message, const char* mode)
{
    if (std::strcmp(mode, "scalar-direct") == 0)
        return static_cast<const Root*>(message)->count() == 456;
    if (std::strncmp(mode, "implicit-", 9) == 0)
    {
        const auto& root = *static_cast<const Implicit*>(message);
        const auto& unknown = root.GetReflection()->GetUnknownFields(root);
        return root.text().empty() && root.blob().empty() && root.count() == 123 && root.labels_size() == 3 && root.labels(0) == "first" && root.labels(1).empty() &&
               root.labels(2) == "last" && unknown.field_count() == 1 && unknown.field(0).varint() == 777;
    }
    if (std::strstr(mode, "-wire"))
    {
        const auto& unknown = message->GetReflection()->GetUnknownFields(*message);
        if (unknown.field_count() != 1 || unknown.field(0).number() != 400 || unknown.field(0).varint() != 777)
            return false;
    }

    if (std::strcmp(mode, "oneof-wire") == 0)
    {
        const auto& root = *static_cast<const OneofRoot*>(message);
        return root.has_status() && root.status() == SECOND && !root.has_direction();
    }
    if (std::strcmp(mode, "map-wire") == 0)
    {
        const auto& children = static_cast<const MapRoot*>(message)->children();
        const auto found = children.find("entry");
        return children.size() == 1 && found != children.end() && found->second.text() == "mapped";
    }
    if (std::strcmp(mode, "extension-wire") == 0)
    {
        const auto& root = *static_cast<const ExtendedRoot*>(message);
        return root.HasExtension(label) && root.GetExtension(label) == "extended" && root.HasExtension(detail) && root.GetExtension(detail).text() == "extension child";
    }
    if (std::strncmp(mode, "lifetime-", 9) != 0 && std::strncmp(mode, "arena-", 6) != 0)
        return true;

    const auto& root = *static_cast<const Root*>(message);
    const auto& unknown = root.GetReflection()->GetUnknownFields(root);
    return !root.has_text() && root.text().empty() && !root.has_caption() && root.caption() == "fallback" && !root.has_blob() && root.blob().empty() && root.labels_size() == 2 &&
           root.labels(0).empty() && root.labels(1) == "kept" && root.scores_size() == 1 && root.scores(0) == 42 && root.count() == 234 &&
           root.signed_value() == -1234567890123LL && root.unsigned_value() == 12345678901234ULL && root.enabled() && root.ratio() == 1.25 && root.direction().x() == 12 &&
           root.direction().text().empty() && !root.direction().has_text() && root.direction().next().text() == "retained" && root.samples_size() == 1 &&
           root.samples(0).text() == "sample" && unknown.field_count() == 4 && unknown.field(0).number() == 100 && unknown.field(0).varint() == 777 &&
           unknown.field(1).number() == 10 && unknown.field(1).varint() == 888 && unknown.field(2).number() == 101 &&
           unknown.field(2).group().field(0).length_delimited() == "opaque" && unknown.field(3).number() == 102 && unknown.field(3).length_delimited().empty();
}

EXPORT void shutdown_owner()
{
    google::protobuf::ShutdownProtobufLibrary();
}

#elif defined(CONSUMER)
#include "core/sdk/protobuf.hpp"
#include "adapters/protobuf.hpp"

namespace
{
void Check(bool condition)
{
    if (!condition)
        throw std::runtime_error("protobuf regression assertion failed");
}

template <class T, class Edit>
void Wire(google::protobuf::Message& foreign, Edit edit)
{
    using namespace source2rust::sdk_adapters;
    std::vector<uint8_t> bytes(ProtobufMessage_ByteSize(&foreign));
    Check(ProtobufMessage_Serialize(&foreign, bytes.data(), bytes.size()));

    T local;
    Check(local.ParseFromArray(bytes.data(), static_cast<int>(bytes.size())));
    const auto& unknown = local.GetReflection()->GetUnknownFields(local);
    Check(unknown.field_count() == 1 && unknown.field(0).number() == 400 && unknown.field(0).varint() == 777);
    edit(local);

    bytes.resize(local.ByteSizeLong());
    Check(local.SerializeToArray(bytes.data(), static_cast<int>(bytes.size())));
    Check(ProtobufMessage_Parse(&foreign, bytes.data(), bytes.size()));

    bytes.resize(ProtobufMessage_ByteSize(&foreign));
    Check(ProtobufMessage_Serialize(&foreign, bytes.data(), bytes.size()));
    T restored;
    Check(restored.ParseFromArray(bytes.data(), static_cast<int>(bytes.size())));
    Check(restored.SerializeAsString() == local.SerializeAsString());
}

void Safe(google::protobuf::Message& message)
{
    using namespace source2rust::protobuf;
    using Kind = S2RUserMessageValueType;
    float input[3]{1, 2, 3};
    float output[3]{-1, -1, -1};
    auto* bytes = reinterpret_cast<uint8_t*>(output);
    const auto* value = reinterpret_cast<const uint8_t*>(input);
    Check(Read(message, "direction", -1, Kind::Vector, bytes, sizeof(output)));
    Check(output[0] == 0 && output[1] == 0 && output[2] == 0);
    Check(Write(message, "direction", -1, Kind::Vector, value, sizeof(input)));
    Check(Read(message, "direction", -1, Kind::Vector, bytes, sizeof(output)));
    Check(std::memcmp(input, output, sizeof(input)) == 0);
    Check(Write(message, "direction.next.x", -1, Kind::Float32, value, sizeof(float)));
    Check(Read(message, "direction.next.x", -1, Kind::Float32, bytes, sizeof(float)) && output[0] == 1);
    Check(Write(message, "samples", -2, Kind::Vector, value, sizeof(input)));
    Check(Read(message, "samples[0].y", -1, Kind::Float32, bytes, sizeof(float)) && output[0] == 2);
    Check(!Read(message, "samples", 1, Kind::Vector, bytes, sizeof(output)));
    Check(!Read(message, "samples[-1].x", -1, Kind::Float32, bytes, sizeof(float)));
    Check(!Write(message, "direction", -1, Kind::Int32, value, sizeof(int32_t)));
    Check(!Read(message, "missing", -1, Kind::Vector, bytes, sizeof(output)));
    Check(ClearField(message, "direction"));
    uint8_t present = 1;
    Check(HasField(message, "direction", &present) && !present);
}

void Sys(google::protobuf::Message& message)
{
    using namespace source2rust::sdk_adapters;
    const auto* descriptor = ProtobufMessage_Descriptor(&message);
    const auto* direction = ProtobufDescriptor_Find(descriptor, "direction");
    const auto* child = ProtobufField_MessageType(direction);
    Check(ProtobufDescriptor_FieldCount(child) == 5);
    const auto* next = ProtobufDescriptor_Find(child, "next");
    Check(ProtobufField_MessageType(next) == child);
    const auto* status = ProtobufDescriptor_Find(descriptor, "status");
    Check(ProtobufEnum_Count(ProtobufField_EnumType(status)) == 2);
    Check(ProtobufMessage_GetEnumValue(&message, status, -1) == 7);
    auto* nested = ProtobufMessage_MutableMessage(&message, direction, -1);
    const auto* x = ProtobufDescriptor_Find(child, "x");
    ProtobufMessage_SetFloat(nested, x, -1, 4.0f);
    Check(ProtobufMessage_GetFloat(ProtobufMessage_GetMessage(&message, direction, -1), x, -1) == 4.0f);
    const auto* samples = ProtobufDescriptor_Find(descriptor, "samples");
    auto* item = ProtobufMessage_MutableMessage(&message, samples, 0);
    ProtobufMessage_SetFloat(item, x, -1, 5.0f);
    Check(ProtobufMessage_Count(&message, samples) == 1);
    Check(ProtobufMessage_GetFloat(ProtobufMessage_GetMessage(&message, samples, 0), x, -1) == 5.0f);
    bool rejected = false;
    try
    {
        ProtobufMessage_GetMessage(&message, samples, 1);
    }
    catch (const std::out_of_range&)
    {
        rejected = true;
    }
    Check(rejected);
    rejected = false;
    try
    {
        ProtobufMessage_GetFloat(&message, x, -1);
    }
    catch (const std::invalid_argument&)
    {
        rejected = true;
    }
    Check(rejected);
    ProtobufMessage_ClearField(&message, direction);
    Check(ProtobufMessage_Count(&message, direction) == 0);
}

void Lifetime(google::protobuf::Message& message, bool sys)
{
    using namespace source2rust::sdk_adapters;
    const auto* descriptor = ProtobufMessage_Descriptor(&message);
    auto field = [&](const char* name)
    {
        return ProtobufDescriptor_Find(descriptor, name);
    };
    auto write = [&](const char* name, int index, const char* value, size_t length)
    {
        if (sys)
        {
            const auto* target = field(name);
            if (index == -2)
                index = ProtobufMessage_Count(&message, target);
            ProtobufMessage_SetString(&message, target, index, value, length);
        }
        else
            Check(source2rust::protobuf::WriteString(message, name, index, reinterpret_cast<const uint8_t*>(value), static_cast<uint32_t>(length)));
    };
    auto clear = [&](const char* name)
    {
        if (sys)
            ProtobufMessage_ClearField(&message, field(name));
        else
            Check(source2rust::protobuf::ClearField(message, name));
    };

    for (const auto* name : {"text", "caption", "blob"})
    {
        write(name, -1, "changed", 7);
        write(name, -1, "", 0);
        Check(ProtobufMessage_Count(&message, field(name)) == 1);
        std::string scratch;
        Check(message.GetReflection()->GetStringReference(message, field(name), &scratch).empty());
        clear(name);
    }
    write("blob", -1, "a\0b", 3);
    clear("blob");
    write("labels", -2, "discard", 7);
    clear("labels");
    write("labels", -2, "", 0);
    write("labels", -2, "replace", 7);
    write("labels", 1, "kept", 4);

    if (sys)
    {
        ProtobufMessage_SetInt32(&message, field("scores"), 0, 1);
        ProtobufMessage_SetInt32(&message, field("scores"), 0, 42);
        auto* direction = ProtobufMessage_MutableMessage(&message, field("direction"), -1);
        const auto* child = ProtobufMessage_Descriptor(direction);
        const auto* text = ProtobufDescriptor_Find(child, "text");
        ProtobufMessage_SetString(direction, text, -1, "clear", 5);
        ProtobufMessage_ClearField(direction, text);
        auto* next = ProtobufMessage_MutableMessage(direction, ProtobufDescriptor_Find(child, "next"), -1);
        ProtobufMessage_SetString(next, text, -1, "retained", 8);
        auto* sample = ProtobufMessage_MutableMessage(&message, field("samples"), 0);
        ProtobufMessage_SetString(sample, text, -1, "sample", 6);
        ProtobufMessage_SetUInt32(&message, field("count"), -1, 234);
        ProtobufMessage_SetInt64(&message, field("signed_value"), -1, -1234567890123LL);
        ProtobufMessage_SetUInt64(&message, field("unsigned_value"), -1, 12345678901234ULL);
        ProtobufMessage_SetBool(&message, field("enabled"), -1, true);
        ProtobufMessage_SetDouble(&message, field("ratio"), -1, 1.25);
        // Reacquire after operations that can replace nested messages.
        direction = ProtobufMessage_MutableMessage(&message, field("direction"), -1);
        ProtobufMessage_SetFloat(direction, ProtobufDescriptor_Find(child, "x"), -1, 12.0f);
    }
    else
    {
        const int32_t score = 42;
        Check(source2rust::protobuf::Write(message, "scores", -2, S2RUserMessageValueType::Int32, reinterpret_cast<const uint8_t*>(&score), sizeof(score)));
        write("direction.text", -1, "clear", 5);
        clear("direction.text");
        write("direction.next.text", -1, "retained", 8);
        int32_t index = -1;
        Check(source2rust::protobuf::AddMessage(message, "samples", &index) && index == 0);
        write("samples[0].text", -1, "sample", 6);
        write("labels", -2, "remove", 6);
        Check(source2rust::protobuf::RemoveRepeated(message, "labels", 2));

        const auto before = message.SerializePartialAsString();
        Check(!source2rust::protobuf::WriteString(message, "missing", -1, nullptr, 0));
        Check(before == message.SerializePartialAsString());
        auto scalar = [&]<class T>(const char* name, S2RUserMessageValueType kind, T value)
        {
            Check(source2rust::protobuf::Write(message, name, -1, kind, reinterpret_cast<const uint8_t*>(&value), sizeof(value)));
        };
        scalar("count", S2RUserMessageValueType::UInt32, uint32_t{234});
        scalar("signed_value", S2RUserMessageValueType::Int64, int64_t{-1234567890123LL});
        scalar("unsigned_value", S2RUserMessageValueType::UInt64, uint64_t{12345678901234ULL});
        scalar("enabled", S2RUserMessageValueType::Bool, uint8_t{1});
        scalar("ratio", S2RUserMessageValueType::Float64, 1.25);
        scalar("direction.x", S2RUserMessageValueType::Float32, 12.0f);
        Check(source2rust::protobuf::Write(message, "scores", 0, S2RUserMessageValueType::Int32, reinterpret_cast<const uint8_t*>(&score), sizeof(score)));
    }
}

void ImplicitStrings(google::protobuf::Message& message, bool sys)
{
    using namespace source2rust::sdk_adapters;
    auto write = [&](const char* name, int index, std::string_view value)
    {
        if (!sys)
            return source2rust::protobuf::WriteString(message, name, index, reinterpret_cast<const uint8_t*>(value.data()), static_cast<uint32_t>(value.size()));
        const auto* field = ProtobufDescriptor_Find(ProtobufMessage_Descriptor(&message), name);
        if (index == -2)
            index = ProtobufMessage_Count(&message, field);
        try
        {
            ProtobufMessage_SetString(&message, field, index, value.data(), value.size());
            return true;
        }
        catch (const std::invalid_argument&)
        {
            return false;
        }
    };
    Check(write("text", -1, "changed"));
    const auto before = message.SerializePartialAsString();
    Check(!write("text", -1, std::string_view("\xff", 1)));
    Check(message.SerializePartialAsString() == before);
    Check(write("text", -1, ""));
    Check(write("blob", -1, std::string_view("a\0b", 3)));
    Check(write("blob", -1, ""));
    Check(write("labels", -2, "first"));
    Check(write("labels", -2, ""));
    Check(write("labels", -2, "last"));
}
}  // namespace

EXPORT bool consume(google::protobuf::Message* message, const char* mode)
{
    try
    {
        if (std::strcmp(mode, "control") == 0)
            message->GetDescriptor()->FindFieldByName("direction")->message_type();
        else if (std::strcmp(mode, "safe") == 0)
            Safe(*message);
        else if (std::strcmp(mode, "sys") == 0)
            Sys(*message);
        else if (std::strcmp(mode, "scalar-direct") == 0)
        {
            const auto* field = message->GetDescriptor()->FindFieldByName("count");
            source2rust::sdk_adapters::ProtobufMessage_SetUInt32(message, field, -1, 456);
            Check(source2rust::sdk_adapters::ProtobufMessage_GetUInt32(message, field, -1) == 456);
        }
        else if (std::strncmp(mode, "implicit-", 9) == 0)
            ImplicitStrings(*message, std::strstr(mode, "sys") != nullptr);
        else if (std::strcmp(mode, "oneof-wire") == 0)
            Wire<OneofRoot>(*message,
                            [](auto& local)
                            {
                                Check(local.has_direction() && local.direction().text() == "original");
                                local.set_status(SECOND);
                            });
        else if (std::strcmp(mode, "map-wire") == 0)
            Wire<MapRoot>(*message,
                          [](auto& local)
                          {
                              Check(local.children().size() == 1 && local.children().at("old").text() == "original");
                              local.clear_children();
                              (*local.mutable_children())["entry"].set_text("mapped");
                          });
        else if (std::strcmp(mode, "extension-wire") == 0)
            Wire<ExtendedRoot>(*message,
                               [](auto& local)
                               {
                                   Check(local.HasExtension(label) && local.GetExtension(label) == "original");
                                   local.SetExtension(label, "extended");
                                   local.MutableExtension(detail)->set_text("extension child");
                               });
        else if (std::strncmp(mode, "lifetime-", 9) == 0 || std::strncmp(mode, "arena-", 6) == 0)
            Lifetime(*message, std::strstr(mode, "sys") != nullptr);
        else if (std::strcmp(mode, "oneof-safe") == 0)
        {
            float output[3]{};
            Check(!source2rust::protobuf::Read(*message, "direction", -1, S2RUserMessageValueType::Vector, reinterpret_cast<uint8_t*>(output), sizeof(output)));
        }
        else if (std::strcmp(mode, "oneof-sys") == 0 || std::strcmp(mode, "map-sys") == 0)
        {
            bool rejected = false;
            try
            {
                source2rust::sdk_adapters::ProtobufMessage_Descriptor(message);
            }
            catch (const std::invalid_argument&)
            {
                rejected = true;
            }
            Check(rejected);
        }
        else if (std::strcmp(mode, "map-safe") == 0)
        {
            int32_t count = -1;
            Check(!source2rust::protobuf::RepeatedCount(*message, "children", &count));
        }
        else if (std::strcmp(mode, "options") == 0)
        {
            google::protobuf::FieldOptions field;
            google::protobuf::MessageOptions type;
            Check(source2rust::protobuf::CopyOptions(*message, field) && field.weak());
            Check(source2rust::protobuf::CopyOptions(*message, type) && type.map_entry());
        }
        else
            return false;
        return true;
    }
    catch (const std::exception& error)
    {
        std::fprintf(stderr, "%s\n", error.what());
        return false;
    }
}

#else
namespace
{
#ifdef _WIN32
using Library = HMODULE;

Library Open(const char* path)
{
    return LoadLibraryA(path);
}

void* Symbol(Library library, const char* name)
{
    return reinterpret_cast<void*>(GetProcAddress(library, name));
}

void Close(Library library)
{
    FreeLibrary(library);
}
#else
using Library = void*;

Library Open(const char* path)
{
    return dlopen(path, RTLD_NOW | RTLD_LOCAL);
}

void* Symbol(Library library, const char* name)
{
    return dlsym(library, name);
}

void Close(Library library)
{
    dlclose(library);
}
#endif
}  // namespace

int main(int argc, char** argv)
{
    if (argc != 4)
        return 1;
    auto owner = Open(argv[1]);
    auto consumer = Open(argv[2]);
    if (!owner || !consumer)
        return 2;
    const auto create = reinterpret_cast<google::protobuf::Message* (*) (int)>(Symbol(owner, "create_message"));
    const auto destroy = reinterpret_cast<void (*)(google::protobuf::Message*)>(Symbol(owner, "destroy_message"));
    const auto verify = reinterpret_cast<bool (*)()>(Symbol(owner, "verify_owner"));
    const auto verify_message = reinterpret_cast<bool (*)(const google::protobuf::Message*, const char*)>(Symbol(owner, "verify_message"));
    const auto shutdown = reinterpret_cast<void (*)()>(Symbol(owner, "shutdown_owner"));
    const auto consume = reinterpret_cast<bool (*)(google::protobuf::Message*, const char*)>(Symbol(consumer, "consume"));
    if (!create || !destroy || !verify || !verify_message || !shutdown || !consume)
        return 3;
    const int kind = std::strncmp(argv[3], "implicit-", 9) == 0    ? (std::strstr(argv[3], "arena") ? 7 : 6)
                     : std::strncmp(argv[3], "oneof-", 6) == 0     ? 1
                     : std::strncmp(argv[3], "map-", 4) == 0       ? 2
                     : std::strcmp(argv[3], "extension-wire") == 0 ? 5
                     : std::strcmp(argv[3], "options") == 0        ? 3
                     : std::strncmp(argv[3], "arena-", 6) == 0     ? 4
                                                                   : 0;
    auto* message = create(kind);
    if (!consume(message, argv[3]))
        return 4;
    if (std::strcmp(argv[3], "control") == 0)
        // The control intentionally taints the pool; do not run its destructor.
        std::_Exit(verify() ? 5 : 0);
    if (!verify_message(message, argv[3]))
        return 8;
    Close(consumer);
#ifdef _WIN32
    if (GetModuleHandleA(argv[2]))
        return 7;
#else
    if (auto retained = dlopen(argv[2], RTLD_NOW | RTLD_NOLOAD))
    {
        dlclose(retained);
        return 7;
    }
#endif
    if (!verify_message(message, argv[3]))
        return 9;
    destroy(message);
    if (!verify())
        return 6;
    shutdown();
    Close(owner);
    return 0;
}
#endif
