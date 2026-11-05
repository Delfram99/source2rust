#include <google/protobuf/descriptor.pb.h>
#include <google/protobuf/message.h>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <stdexcept>

#ifdef _WIN32
#include <windows.h>
#define EXPORT extern "C" __declspec(dllexport)
#else
#include <dlfcn.h>
#define EXPORT extern "C" __attribute__((visibility("default")))
#endif

#if defined(OWNER)
#include "parent.pb.h"

EXPORT google::protobuf::Message* create_message(int kind)
{
    if (kind == 1)
        return new OneofRoot;
    if (kind == 2)
        return new MapRoot;
    if (kind == 3)
    {
        auto* options = new ForeignOptions;
        options->set_padding("A different generated C++ layout");
        options->set_weak(true);
        options->set_map_entry(true);
        return options;
    }
    return new Root;
}

EXPORT bool verify_owner()
{
    return &Child::descriptor()->file()->options() == &google::protobuf::FileOptions::default_instance();
}

EXPORT void destroy_message(google::protobuf::Message* message)
{
    delete message;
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
    Check(ProtobufDescriptor_FieldCount(child) == 4);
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
    const auto shutdown = reinterpret_cast<void (*)()>(Symbol(owner, "shutdown_owner"));
    const auto consume = reinterpret_cast<bool (*)(google::protobuf::Message*, const char*)>(Symbol(consumer, "consume"));
    if (!create || !destroy || !verify || !shutdown || !consume)
        return 3;
    const int kind = std::strncmp(argv[3], "oneof-", 6) == 0 ? 1 : std::strncmp(argv[3], "map-", 4) == 0 ? 2 : std::strcmp(argv[3], "options") == 0 ? 3 : 0;
    auto* message = create(kind);
    if (!consume(message, argv[3]))
        return 4;
    if (std::strcmp(argv[3], "control") == 0)
        // The control intentionally taints the pool; do not run its destructor.
        std::_Exit(verify() ? 5 : 0);
    destroy(message);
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
    if (!verify())
        return 6;
    shutdown();
    Close(owner);
    return 0;
}
#endif
