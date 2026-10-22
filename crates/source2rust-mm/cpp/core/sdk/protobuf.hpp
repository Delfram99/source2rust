#pragma once

#include "rust_abi.hpp"
#include <google/protobuf/message.h>
#include <string_view>

namespace source2rust::protobuf
{

bool Read(const google::protobuf::Message& message, const char* path, int32_t index, S2RUserMessageValueType kind,
          uint8_t* output, uint32_t size);
bool Write(google::protobuf::Message& message, const char* path, int32_t index, S2RUserMessageValueType kind,
           const uint8_t* input, uint32_t size);
bool ReadString(const google::protobuf::Message& message, const char* path, int32_t index, uint8_t* output,
                uint32_t capacity, uint32_t* length);
bool WriteString(google::protobuf::Message& message, const char* path, int32_t index, const uint8_t* input, uint32_t length);
bool HasField(const google::protobuf::Message& message, const char* path, uint8_t* output);
bool RepeatedCount(const google::protobuf::Message& message, const char* path, int32_t* output);
bool RemoveRepeated(google::protobuf::Message& message, const char* path, int32_t index);
bool AddMessage(google::protobuf::Message& message, const char* path, int32_t* index);
bool ClearField(google::protobuf::Message& message, const char* path);
bool CopyBytes(std::string_view text, uint8_t* output, uint32_t capacity, uint32_t* length);

}  // namespace source2rust::protobuf
