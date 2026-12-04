#pragma once

#include <engine2/serversideclient.h>
#include <tier0/utlvector.h>
#include <memory>

namespace source2rust::sdk_adapters
{
template <class T>
struct LessContext
{
    bool (*callback)(const T*, const T*, void*);
    void* data;

    static bool Invoke(const T& a, const T& b, void* context)
    {
        const auto& self = *static_cast<LessContext*>(context);
        return self.callback(std::addressof(a), std::addressof(b), self.data);
    }
};

using IntVectorBaseElement = int;
using IntVectorBaseLess = bool (*)(const IntVectorBaseElement*, const IntVectorBaseElement*, void*);
using IntVectorBaseMatch = bool (*)(const IntVectorBaseElement*, void*);

inline void IntVectorBase_SortWith(CUtlVectorBase<int>* self, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    self->Sort(&LessContext<int>::Invoke, &context);
}

inline void IntVectorBase_SortPredicateWith(CUtlVectorBase<int>* self, IntVectorBaseLess callback, void* data)
{
    self->SortPredicate([=](const auto& a, const auto& b) { return callback(std::addressof(a), std::addressof(b), data); });
}

inline int IntVectorBase_FindMatchWith(const CUtlVectorBase<int>* self, IntVectorBaseMatch callback, void* data)
{
    return self->FindMatch([=](const auto& value) { return callback(std::addressof(value), data); });
}

inline int IntVectorBase_SortedFindWith(const CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    return self->SortedFind(value, &LessContext<int>::Invoke, &context);
}

inline int IntVectorBase_SortedFindLessOrEqualWith(const CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<int>::Invoke, &context);
}

inline int IntVectorBase_SortedFindLessOrEqualRangeWith(const CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data, int start,
                                                        int stop)
{
    LessContext<int> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<int>::Invoke, &context, start, stop);
}

inline int IntVectorBase_SortedInsertWith(CUtlVectorBase<int>* self, const IntVectorBaseElement& value, IntVectorBaseLess callback, void* data)
{
    LessContext<int> context{callback, data};
    return self->SortedInsert(value, &LessContext<int>::Invoke, &context);
}

using ClientVectorBaseElement = CServerSideClientBase*;
using ClientVectorBaseLess = bool (*)(const ClientVectorBaseElement*, const ClientVectorBaseElement*, void*);
using ClientVectorBaseMatch = bool (*)(const ClientVectorBaseElement*, void*);

inline void ClientVectorBase_SortWith(CUtlVectorBase<CServerSideClientBase*>* self, ClientVectorBaseLess callback, void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    self->Sort(&LessContext<CServerSideClientBase*>::Invoke, &context);
}

inline void ClientVectorBase_SortPredicateWith(CUtlVectorBase<CServerSideClientBase*>* self, ClientVectorBaseLess callback, void* data)
{
    self->SortPredicate([=](const auto& a, const auto& b) { return callback(std::addressof(a), std::addressof(b), data); });
}

inline int ClientVectorBase_FindMatchWith(const CUtlVectorBase<CServerSideClientBase*>* self, ClientVectorBaseMatch callback, void* data)
{
    return self->FindMatch([=](const auto& value) { return callback(std::addressof(value), data); });
}

inline int ClientVectorBase_SortedFindWith(const CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback, void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedFind(value, &LessContext<CServerSideClientBase*>::Invoke, &context);
}

inline int ClientVectorBase_SortedFindLessOrEqualWith(const CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback,
                                                      void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<CServerSideClientBase*>::Invoke, &context);
}

inline int ClientVectorBase_SortedFindLessOrEqualRangeWith(const CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback,
                                                           void* data, int start, int stop)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedFindLessOrEqual(value, &LessContext<CServerSideClientBase*>::Invoke, &context, start, stop);
}

inline int ClientVectorBase_SortedInsertWith(CUtlVectorBase<CServerSideClientBase*>* self, const ClientVectorBaseElement& value, ClientVectorBaseLess callback, void* data)
{
    LessContext<CServerSideClientBase*> context{callback, data};
    return self->SortedInsert(value, &LessContext<CServerSideClientBase*>::Invoke, &context);
}
}  // namespace source2rust::sdk_adapters
