// Adapted from CounterStrikeSharp.SchemaGen and demofile-net; see ../NOTICE.md.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::Result;
use crate::model::{Atomic, Category, Field, Schema};

const IGNORE_CLASSES: &[&str] = &[
    "GameTime_t",
    "GameTick_t",
    "AttachmentHandle_t",
    "CGameSceneNodeHandle",
    "HSequence",
    "CAttributeManager::cached_attribute_float_t",
    "QuestProgress::Reason",
    "IChoreoServices::ScriptState_t",
    "IChoreoServices::ChoreoState_t",
    "SpawnPointCoopEnemy::BotDefaultBehavior_t",
    "CLogicBranchList::LogicBranchListenerLastState_t",
    "SimpleConstraintSoundProfile::SimpleConstraintsSoundProfileKeypoints_t",
    "MoodAnimationLayer_t",
    "SoundeventPathCornerPairNetworked_t",
    "AISound_t",
    "CAttachmentNameSymbolWithStorage",
    "CAnimGraph2ParamAutoResetOptionalRef",
];

const IGNORE_PATTERNS: &[&str] = &[
    "CResourceNameTyped",
    "CEntityOutputTemplate",
    "CVariantBase",
    "HSCRIPT",
    "KeyValues3",
    "Unknown",
    "CUtlDict",
    "CUtlOrderedMap",
    "CAnimGraph2ParamOptionalRef",
    "CUtlHashtable",
    "CSmartPtr",
    "CUtlLeanVector",
    "CUtlBinaryBlock",
    "CEntityNameString",
    "BASEPTR",
    "ENTITYFUNCPTR",
    "USEPTR",
];

const EXTRA_ROOTS: &[&str] = &[
    "CTakeDamageInfo",
    "CTakeDamageResult",
    "CEntitySubclassVDataBase",
    "CFiringModeFloat",
    "CFiringModeInt",
    "CSkillFloat",
    "CSkillInt",
    "CRangeFloat",
    "CNavLinkAnimgraphVar",
    "DecalGroupOption_t",
    "DestructibleHitGroupToDestroy_t",
    "PrecipitationFilter_t",
];

pub fn select(schema: &mut Schema) -> Result<Vec<String>> {
    schema.classes.retain(|name, _| !IGNORE_CLASSES.contains(&name.as_str()));

    // Reject inheritance cycles before expanding descendants or selecting roots.
    for class in schema.classes.values() {
        let mut seen = BTreeSet::new();
        let mut current = Some(class);
        while let Some(class) = current {
            if !seen.insert(&class.name) {
                return Err(format!("inheritance cycle at {}", class.name).into());
            }

            current = class.parent.as_ref().and_then(|parent| schema.classes.get(parent));
        }
    }

    let mut children: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for class in schema.classes.values() {
        if let Some(parent) = &class.parent {
            children.entry(parent).or_default().push(&class.name);
        }
    }

    let mut edges: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for class in schema.classes.values() {
        edges.entry(&class.name).or_default();
        if let Some(parent) = &class.parent {
            edges.entry(&class.name).or_default().insert(parent);
        }

        for field in &class.fields {
            let mut current = Some(&field.ty);
            while let Some(ty) = current {
                if matches!(ty.category, Category::DeclaredClass | Category::DeclaredEnum) {
                    edges.entry(&class.name).or_default().insert(&ty.name);
                }
                current = ty.inner.as_deref();
            }

            if field.ty.category == Category::Pointer {
                let inner = field.ty.inner.as_ref().ok_or("pointer has no inner type")?;
                let mut descendants: VecDeque<_> = children
                    .get(inner.name.as_str())
                    .into_iter()
                    .flatten()
                    .map(|child| (class.name.as_str(), *child))
                    .collect();
                while let Some((parent, child)) = descendants.pop_front() {
                    edges.entry(parent).or_default().insert(child);
                    descendants.extend(children.get(child).into_iter().flatten().map(|next| (child, *next)));
                }
            }
        }
    }

    let mut roots: BTreeSet<&str> = include_str!("../network_classes.txt")
        .lines()
        .chain(EXTRA_ROOTS.iter().copied())
        .collect();
    roots.extend(schema.classes.keys().filter(|name| name.contains("VData")).map(String::as_str));
    let vertices: BTreeSet<&str> = edges
        .keys()
        .copied()
        .chain(edges.values().flat_map(|targets| targets.iter().copied()))
        .collect();
    let missing = roots
        .iter()
        .filter(|root| !vertices.contains(**root))
        .map(|name| (*name).to_owned())
        .collect();

    let mut queue: VecDeque<&str> = roots.into_iter().filter(|root| vertices.contains(root)).collect();
    let mut visited = BTreeSet::new();

    while let Some(name) = queue.pop_front() {
        if visited.insert(name.to_owned()) {
            queue.extend(edges.get(name).into_iter().flatten().copied());
        }
    }

    schema.classes.retain(|name, _| visited.contains(name));
    for class in schema.classes.values_mut() {
        class.fields.retain(emit_field);
    }

    Ok(missing)
}

pub fn emit_field(field: &Field) -> bool {
    let ty = &field.ty;
    if IGNORE_PATTERNS.iter().any(|pattern| ty.name.contains(pattern))
        || IGNORE_CLASSES.contains(&ty.name.as_str())
        || ["m_VoteOptions", "m_aShootSounds", "m_pVecRelationships"].contains(&field.name.as_str())
        || matches!(ty.category, Category::Bitfield | Category::None)
    {
        return false;
    }

    if ty.category == Category::Atomic
        && ty.atomic == Some(Atomic::Collection)
        && ty.inner.as_ref().is_some_and(|inner| IGNORE_CLASSES.contains(&inner.name.as_str()))
    {
        return false;
    }

    if ty.category == Category::Pointer {
        return ty.inner.as_ref().is_some_and(|inner| {
            inner.category == Category::DeclaredClass || (inner.category == Category::Builtin && inner.name == "char")
        });
    }

    true
}
