use std::ops::RangeInclusive;

use phf::phf_map;

/// TODO: 暂时不支持 GNAT 的扩展，但后续可以考虑添加
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum PragmaKind {
    // 错误的 Pragma
    Error,

    // 配置编译指令（Configuration pragmas）- 按 GNAT 顺序
    DiscardNames,
    NormalizeScalars,
    LockingPolicy,
    QueuingPolicy,
    TaskDispatchingPolicy,
    Restrictions,
    Reviewable,
    Suppress,
    Warnings,

    // 剩余指令名称 - 按 GNAT 顺序
    AllCallsRemote,
    Asynchronous,
    Atomic,
    AtomicComponents,
    AttachHandler,
    Controlled,
    Convention,
    Elaborate,
    ElaborateAll,
    ElaborateBody,
    Export,
    Import,
    Inline,
    InspectionPoint,
    InterruptHandler,
    InterruptPriority,
    LinkerOptions,
    List,
    Optimize,
    Pack,
    Page,
    Preelaborate,
    Priority,
    Pure,
    RemoteCallInterface,
    RemoteTypes,
    SharedPassive,
    Volatile,
    VolatileComponents,
    StorageSize, // 被AttributeKind共用，需要显式转换
}

static PRAGMA_MAP: phf::Map<&'static str, PragmaKind> = phf_map! {
    "DISCARD_NAMES" => PragmaKind::DiscardNames,
    "NORMALIZE_SCALARS" => PragmaKind::NormalizeScalars,
    "LOCKING_POLICY" => PragmaKind::LockingPolicy,
    "QUEUING_POLICY" => PragmaKind::QueuingPolicy,
    "TASK_DISPATCHING_POLICY" => PragmaKind::TaskDispatchingPolicy,
    "RESTRICTIONS" => PragmaKind::Restrictions,
    "REVIEWABLE" => PragmaKind::Reviewable,
    "SUPPRESS" => PragmaKind::Suppress,
    "WARNINGS" => PragmaKind::Warnings,
    "ALL_CALLS_REMOTE" => PragmaKind::AllCallsRemote,
    "ASYNCHRONOUS" => PragmaKind::Asynchronous,
    "ATOMIC" => PragmaKind::Atomic,
    "ATOMIC_COMPONENTS" => PragmaKind::AtomicComponents,
    "ATTACH_HANDLER" => PragmaKind::AttachHandler,
    "CONTROLLED" => PragmaKind::Controlled,
    "CONVENTION" => PragmaKind::Convention,
    "ELABORATE" => PragmaKind::Elaborate,
    "ELABORATE_ALL" => PragmaKind::ElaborateAll,
    "ELABORATE_BODY" => PragmaKind::ElaborateBody,
    "EXPORT" => PragmaKind::Export,
    "IMPORT" => PragmaKind::Import,
    "INLINE" => PragmaKind::Inline,
    "INSPECTION_POINT" => PragmaKind::InspectionPoint,
    "INTERRUPT_HANDLER" => PragmaKind::InterruptHandler,
    "INTERRUPT_PRIORITY" => PragmaKind::InterruptPriority,
    "LINKER_OPTIONS" => PragmaKind::LinkerOptions,
    "LIST" => PragmaKind::List,
    "OPTIMIZE" => PragmaKind::Optimize,
    "PACK" => PragmaKind::Pack,
    "PAGE" => PragmaKind::Page,
    "PREELABORATE" => PragmaKind::Preelaborate,
    "PRIORITY" => PragmaKind::Priority,
    "PURE" => PragmaKind::Pure,
    "REMOTE_CALL_INTERFACE" => PragmaKind::RemoteCallInterface,
    "REMOTE_TYPES" => PragmaKind::RemoteTypes,
    "SHARED_PASSIVE" => PragmaKind::SharedPassive,
    "VOLATILE" => PragmaKind::Volatile,
    "VOLATILE_COMPONENTS" => PragmaKind::VolatileComponents,
    "STORAGE_SIZE" => PragmaKind::StorageSize,
};

const CONFIGURATION_PRAGMA_NAME: RangeInclusive<PragmaKind> = PragmaKind::DiscardNames..=PragmaKind::Warnings;

impl PragmaKind {
    #[inline]
    pub fn from_str(name: &str) -> PragmaKind {
        PRAGMA_MAP
            .get(&name.to_uppercase())
            .unwrap_or(&PragmaKind::Error)
            .clone()
    }

    #[inline]
    pub fn is_configuration_pragma_name(&self) -> bool {
        CONFIGURATION_PRAGMA_NAME.contains(self)
    }
}

impl std::fmt::Display for PragmaKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PragmaKind::DiscardNames => write!(f, "DISCARD_NAMES"),
            PragmaKind::NormalizeScalars => write!(f, "NORMALIZE_SCALARS"),
            PragmaKind::LockingPolicy => write!(f, "LOCKING_POLICY"),
            PragmaKind::QueuingPolicy => write!(f, "QUEUING_POLICY"),
            PragmaKind::TaskDispatchingPolicy => write!(f, "TASK_DISPATCHING_POLICY"),
            PragmaKind::Restrictions => write!(f, "RESTRICTIONS"),
            PragmaKind::Reviewable => write!(f, "REVIEWABLE"),
            PragmaKind::Suppress => write!(f, "SUPPRESS"),
            PragmaKind::Warnings => write!(f, "WARNINGS"),
            PragmaKind::AllCallsRemote => write!(f, "ALL_CALLS_REMOTE"),
            PragmaKind::Asynchronous => write!(f, "ASYNCHRONOUS"),
            PragmaKind::Atomic => write!(f, "ATOMIC"),
            PragmaKind::AtomicComponents => write!(f, "ATOMIC_COMPONENTS"),
            PragmaKind::AttachHandler => write!(f, "ATTACH_HANDLER"),
            PragmaKind::Controlled => write!(f, "CONTROLLED"),
            PragmaKind::Convention => write!(f, "CONVENTION"),
            PragmaKind::Elaborate => write!(f, "ELABORATE"),
            PragmaKind::ElaborateAll => write!(f, "ELABORATE_ALL"),
            PragmaKind::ElaborateBody => write!(f, "ELABORATE_BODY"),
            PragmaKind::Export => write!(f, "EXPORT"),
            PragmaKind::Import => write!(f, "IMPORT"),
            PragmaKind::Inline => write!(f, "INLINE"),
            PragmaKind::InspectionPoint => write!(f, "INSPECTION_POINT"),
            PragmaKind::InterruptHandler => write!(f, "INTERRUPT_HANDLER"),
            PragmaKind::InterruptPriority => write!(f, "INTERRUPT_PRIORITY"),
            PragmaKind::LinkerOptions => write!(f, "LINKER_OPTIONS"),
            PragmaKind::List => write!(f, "LIST"),
            PragmaKind::Optimize => write!(f, "OPTIMIZE"),
            PragmaKind::Pack => write!(f, "PACK"),
            PragmaKind::Page => write!(f, "PAGE"),
            PragmaKind::Preelaborate => write!(f, "PREELABORATE"),
            PragmaKind::Priority => write!(f, "PRIORITY"),
            PragmaKind::Pure => write!(f, "PURE"),
            PragmaKind::RemoteCallInterface => write!(f, "REMOTE_CALL_INTERFACE"),
            PragmaKind::RemoteTypes => write!(f, "REMOTE_TYPES"),
            PragmaKind::SharedPassive => write!(f, "SHARED_PASSIVE"),
            PragmaKind::Volatile => write!(f, "VOLATILE"),
            PragmaKind::VolatileComponents => write!(f, "VOLATILE_COMPONENTS"),
            PragmaKind::StorageSize => write!(f, "STORAGE_SIZE"),
            PragmaKind::Error => write!(f, "ERROR"),
        }
    }
}
