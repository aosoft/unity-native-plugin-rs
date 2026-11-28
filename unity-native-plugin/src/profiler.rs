use crate::bitflag;
use crate::interface::UnityInterface;
use unity_native_plugin_sys::*;

define_unity_interface!(
    UnityProfiler,
    unity_native_plugin_sys::IUnityProfiler,
    0x2CE79ED8316A4833_u64,
    0x87076B2013E1571F_u64
);

#[repr(u16)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum BuiltinProfilerCategory {
    Render = UnityBuiltinProfilerCategory__kUnityProfilerCategoryRender as u16,
    Scripts = UnityBuiltinProfilerCategory__kUnityProfilerCategoryScripts as u16,
    ManagedJobs = UnityBuiltinProfilerCategory__kUnityProfilerCategoryManagedJobs as u16,
    BurstJobs = UnityBuiltinProfilerCategory__kUnityProfilerCategoryBurstJobs as u16,
    GUI = UnityBuiltinProfilerCategory__kUnityProfilerCategoryGUI as u16,
    Physics = UnityBuiltinProfilerCategory__kUnityProfilerCategoryPhysics as u16,
    Animation = UnityBuiltinProfilerCategory__kUnityProfilerCategoryAnimation as u16,
    AI = UnityBuiltinProfilerCategory__kUnityProfilerCategoryAI as u16,
    Audio = UnityBuiltinProfilerCategory__kUnityProfilerCategoryAudio as u16,
    AudioJob = UnityBuiltinProfilerCategory__kUnityProfilerCategoryAudioJob as u16,
    AudioUpdateJob = UnityBuiltinProfilerCategory__kUnityProfilerCategoryAudioUpdateJob as u16,
    Video = UnityBuiltinProfilerCategory__kUnityProfilerCategoryVideo as u16,
    Particles = UnityBuiltinProfilerCategory__kUnityProfilerCategoryParticles as u16,
    Gi = UnityBuiltinProfilerCategory__kUnityProfilerCategoryGi as u16,
    Network = UnityBuiltinProfilerCategory__kUnityProfilerCategoryNetwork as u16,
    Loading = UnityBuiltinProfilerCategory__kUnityProfilerCategoryLoading as u16,
    Other = UnityBuiltinProfilerCategory__kUnityProfilerCategoryOther as u16,
    GC = UnityBuiltinProfilerCategory__kUnityProfilerCategoryGC as u16,
    VSync = UnityBuiltinProfilerCategory__kUnityProfilerCategoryVSync as u16,
    Overhead = UnityBuiltinProfilerCategory__kUnityProfilerCategoryOverhead as u16,
    PlayerLoop = UnityBuiltinProfilerCategory__kUnityProfilerCategoryPlayerLoop as u16,
    Director = UnityBuiltinProfilerCategory__kUnityProfilerCategoryDirector as u16,
    VR = UnityBuiltinProfilerCategory__kUnityProfilerCategoryVR as u16,
    Allocation = UnityBuiltinProfilerCategory__kUnityProfilerCategoryAllocation as u16,
    Internal = UnityBuiltinProfilerCategory__kUnityProfilerCategoryInternal as u16,
    FileIO = UnityBuiltinProfilerCategory__kUnityProfilerCategoryFileIO as u16,
    UISystemLayout = UnityBuiltinProfilerCategory__kUnityProfilerCategoryUISystemLayout as u16,
    UISystemRender = UnityBuiltinProfilerCategory__kUnityProfilerCategoryUISystemRender as u16,
    VFX = UnityBuiltinProfilerCategory__kUnityProfilerCategoryVFX as u16,
    BuildInterface = UnityBuiltinProfilerCategory__kUnityProfilerCategoryBuildInterface as u16,
    Input = UnityBuiltinProfilerCategory__kUnityProfilerCategoryInput as u16,
    VirtualTexturing = UnityBuiltinProfilerCategory__kUnityProfilerCategoryVirtualTexturing as u16,
    GPU = UnityBuiltinProfilerCategory__kUnityProfilerCategoryGPU as u16,
    Physics2D = UnityBuiltinProfilerCategory__kUnityProfilerCategoryPhysics2D as u16,
    NetworkOperations =
        UnityBuiltinProfilerCategory__kUnityProfilerCategoryNetworkOperations as u16,
    UIDetails = UnityBuiltinProfilerCategory__kUnityProfilerCategoryUIDetails as u16,
    Debug = UnityBuiltinProfilerCategory__kUnityProfilerCategoryDebug as u16,
    Jobs = UnityBuiltinProfilerCategory__kUnityProfilerCategoryJobs as u16,
    Text = UnityBuiltinProfilerCategory__kUnityProfilerCategoryText as u16,
}

pub type ProfilerCategoryId = UnityProfilerCategoryId;

#[repr(u16)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ProfilerMarkerFlag {
    Default = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagDefault as u16,
    ScriptUser = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagScriptUser as u16,
    ScriptInvoke = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagScriptInvoke as u16,
    ScriptEnterLeave = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagScriptEnterLeave as u16,
    AvailabilityEditor = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagAvailabilityEditor as u16,
    AvailabilityNonDev = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagAvailabilityNonDev as u16,
    Warning = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagWarning as u16,
    Counter = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagCounter as u16,
    VerbosityDebug = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagVerbosityDebug as u16,
    VerbosityInternal = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagVerbosityInternal as u16,
    VerbosityAdvanced = UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagVerbosityAdvanced as u16,
}

bitflag!(
    ProfilerMarkerFlags,
    ProfilerMarkerFlag,
    UnityProfilerMarkerFlags
);

#[repr(u16)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ProfilerMarkerEventType {
    Begin = UnityProfilerMarkerEventType__kUnityProfilerMarkerEventTypeBegin as u16,
    End = UnityProfilerMarkerEventType__kUnityProfilerMarkerEventTypeEnd as u16,
    Single = UnityProfilerMarkerEventType__kUnityProfilerMarkerEventTypeSingle as u16,
}

impl ProfilerMarkerEventType {
    pub fn from(value: u16) -> Option<Self> {
        use ProfilerMarkerEventType::*;
        if value <= Single as u16 {
            Some(unsafe { std::mem::transmute::<u16, ProfilerMarkerEventType>(value) })
        } else {
            None
        }
    }
}

pub type ProfilerMarkerId = UnityProfilerMarkerId;

#[derive(Clone)]
pub struct ProfilerMarkerDesc {
    pub(crate) native: *const UnityProfilerMarkerDesc,
}

unsafe impl Send for ProfilerMarkerDesc {}

impl std::fmt::Debug for ProfilerMarkerDesc {
    fn fmt(&self, fmt: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            fmt,
            "[desc id={}, flags={}, cat={}, name={:?}]",
            self.id(),
            self.flags().flag,
            self.category_id(),
            self.name()
        )
    }
}

impl ProfilerMarkerDesc {
    pub fn id(&self) -> ProfilerMarkerId {
        unsafe { (*self.native).id as ProfilerMarkerId }
    }

    pub fn flags(&self) -> ProfilerMarkerFlags {
        unsafe { ProfilerMarkerFlags::from((*self.native).flags) }
    }

    pub fn category_id(&self) -> ProfilerCategoryId {
        unsafe { (*self.native).categoryId as ProfilerCategoryId }
    }

    pub fn name(&self) -> &std::ffi::CStr {
        unsafe { std::ffi::CStr::from_ptr((*self.native).name) }
    }
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ProfilerMarkerDataType {
    None = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeNone as u8,
    InstanceId = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeInstanceId_V1 as u8,
    Int32 = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeInt32 as u8,
    UInt32 = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeUInt32 as u8,
    Int64 = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeInt64 as u8,
    UInt64 = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeUInt64 as u8,
    Float = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeFloat as u8,
    Double = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeDouble as u8,
    String = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeString as u8,
    String16 = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeString16 as u8,
    Blob8 = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeBlob8 as u8,
    GfxResourceId = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeGfxResourceId as u8,
    EntityId = UnityProfilerMarkerDataType__kUnityProfilerMarkerDataTypeEntityId as u8,
}

impl ProfilerMarkerDataType {
    pub(crate) fn from(value: u8) -> Option<Self> {
        [
            Self::None,
            Self::InstanceId,
            Self::Int32,
            Self::UInt32,
            Self::Int64,
            Self::UInt64,
            Self::Float,
            Self::Double,
            Self::String,
            Self::String16,
            Self::Blob8,
            Self::GfxResourceId,
            Self::EntityId,
        ]
        .into_iter()
        .find(|ty| *ty as u8 == value)
    }
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ProfilerMarkerDataUnit {
    Undefined = UnityProfilerMarkerDataUnit__kUnityProfilerMarkerDataUnitUndefined as u8,
    TimeNanoseconds =
        UnityProfilerMarkerDataUnit__kUnityProfilerMarkerDataUnitTimeNanoseconds as u8,
    Bytes = UnityProfilerMarkerDataUnit__kUnityProfilerMarkerDataUnitBytes as u8,
    Count = UnityProfilerMarkerDataUnit__kUnityProfilerMarkerDataUnitCount as u8,
    Percent = UnityProfilerMarkerDataUnit__kUnityProfilerMarkerDataUnitPercent as u8,
    FrequencyHz = UnityProfilerMarkerDataUnit__kUnityProfilerMarkerDataUnitFrequencyHz as u8,
}

impl ProfilerMarkerDataUnit {
    #[allow(unused)]
    pub(crate) fn from(value: u8) -> Option<Self> {
        if value <= ProfilerMarkerDataUnit::FrequencyHz as u8 {
            Some(unsafe { std::mem::transmute::<u8, ProfilerMarkerDataUnit>(value) })
        } else {
            None
        }
    }
}

#[repr(C)]
pub struct ProfilerMarkerData<'a> {
    native: UnityProfilerMarkerData,
    data_ref: &'a [u8],
}

impl ProfilerMarkerData<'_> {
    pub fn new<'a>(data_type: ProfilerMarkerDataType, data: &'a [u8]) -> ProfilerMarkerData<'a> {
        ProfilerMarkerData {
            native: UnityProfilerMarkerData {
                type_: data_type as UnityProfilerMarkerDataType,
                reserved0: 0,
                reserved1: 0,
                size: data.len() as u32,
                ptr: data.as_ptr().cast(),
            },
            data_ref: data,
        }
    }

    pub fn data_type(&self) -> ProfilerMarkerDataType {
        unsafe { std::mem::transmute::<u8, ProfilerMarkerDataType>(self.native.type_) }
    }

    pub fn data(&self) -> &'_ [u8] {
        self.data_ref
    }
}

#[repr(u8)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ProfilerFlowEventType {
    Begin = UnityProfilerFlowEventType__kUnityProfilerFlowEventTypeBegin as u8,
    Next = UnityProfilerFlowEventType__kUnityProfilerFlowEventTypeNext as u8,
    End = UnityProfilerFlowEventType__kUnityProfilerFlowEventTypeEnd as u8,
}

impl ProfilerFlowEventType {
    pub fn from(value: u8) -> Option<Self> {
        if value <= ProfilerFlowEventType::End as u8 {
            Some(unsafe { std::mem::transmute::<u8, ProfilerFlowEventType>(value) })
        } else {
            None
        }
    }
}

#[repr(u16)]
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum ProfilerCounterFlag {
    None = UnityProfilerCounterFlags__kUnityProfilerCounterFlagNone as u16,
    FlashOnEndOfFrame = UnityProfilerCounterFlags__kUnityProfilerCounterFlushOnEndOfFrame as u16,
    ResetToZeroOnFlush =
        UnityProfilerCounterFlags__kUnityProfilerCounterFlagResetToZeroOnFlush as u16,
    Atomic = UnityProfilerCounterFlags__kUnityProfilerCounterFlagAtomic as u16,
    Getter = UnityProfilerCounterFlags__kUnityProfilerCounterFlagGetter as u16,
}

bitflag!(
    ProfilerCounterFlags,
    ProfilerCounterFlag,
    UnityProfilerCounterFlags
);

pub type ProfilerThreadId = UnityProfilerThreadId;

pub trait UnityProfilerInterface {
    fn emit_event(
        &self,
        marker_desc: &ProfilerMarkerDesc,
        event_type: ProfilerMarkerEventType,
        event_data: &[ProfilerMarkerData],
    );
    fn is_enabled(&self) -> bool;
    fn is_available(&self) -> bool;
    fn create_marker(
        &self,
        name: &std::ffi::CStr,
        category: ProfilerCategoryId,
        flags: ProfilerMarkerFlags,
        event_data_count: ::std::os::raw::c_int,
    ) -> Result<ProfilerMarkerDesc, ::std::os::raw::c_int>;
    fn set_marker_metadata_name(
        &self,
        desc: &ProfilerMarkerDesc,
        index: ::std::os::raw::c_int,
        metadata_name: &std::ffi::CStr,
        metadata_type: ProfilerMarkerDataType,
        metadata_unit: ProfilerMarkerDataUnit,
    ) -> Result<(), ::std::os::raw::c_int>;
    fn register_thread(
        &self,
        group_name: &std::ffi::CStr,
        name: &std::ffi::CStr,
    ) -> Result<ProfilerThreadId, ::std::os::raw::c_int>;
    fn unregister_thread(&self, thread_id: ProfilerThreadId) -> Result<(), ::std::os::raw::c_int>;
}

pub use UnityProfilerInterface as IUnityProfiler;

macro_rules! impl_profiler {
    ($intf:ty) => {
        impl UnityProfilerInterface for $intf {
            fn emit_event(
                &self,
                marker_desc: &ProfilerMarkerDesc,
                event_type: ProfilerMarkerEventType,
                event_data: &[ProfilerMarkerData],
            ) {
                let buffer;
                let native_data: &[UnityProfilerMarkerData] = match event_data {
                    [] => &[],
                    [data] => std::slice::from_ref(&data.native),
                    _ => {
                        buffer = event_data
                            .iter()
                            .map(|data| data.native)
                            .collect::<Vec<_>>();
                        &buffer
                    }
                };
                unsafe {
                    self.interface().EmitEvent.expect("EmitEvent")(
                        marker_desc.native,
                        event_type as UnityProfilerMarkerEventType,
                        native_data.len() as u16,
                        native_data.as_ptr(),
                    );
                }
            }

            fn is_enabled(&self) -> bool {
                unsafe { self.interface().IsEnabled.expect("IsEnabled")() != 0 }
            }

            fn is_available(&self) -> bool {
                unsafe { self.interface().IsAvailable.expect("IsAvailable")() != 0 }
            }

            fn create_marker(
                &self,
                name: &std::ffi::CStr,
                category: ProfilerCategoryId,
                flags: ProfilerMarkerFlags,
                event_data_count: ::std::os::raw::c_int,
            ) -> Result<ProfilerMarkerDesc, ::std::os::raw::c_int> {
                unsafe {
                    let mut ret = std::ptr::null::<UnityProfilerMarkerDesc>();
                    let result = self.interface().CreateMarker.expect("CreateMarker")(
                        &mut ret,
                        name.as_ptr(),
                        category as _,
                        flags.flag as _,
                        event_data_count,
                    );
                    if result > 0 {
                        Err(result)
                    } else {
                        Ok(ProfilerMarkerDesc { native: ret })
                    }
                }
            }

            fn set_marker_metadata_name(
                &self,
                desc: &ProfilerMarkerDesc,
                index: ::std::os::raw::c_int,
                metadata_name: &std::ffi::CStr,
                metadata_type: ProfilerMarkerDataType,
                metadata_unit: ProfilerMarkerDataUnit,
            ) -> Result<(), ::std::os::raw::c_int> {
                unsafe {
                    let result = self
                        .interface()
                        .SetMarkerMetadataName
                        .expect("SetMarkerMetadataName")(
                        desc.native,
                        index,
                        metadata_name.as_ptr(),
                        metadata_type as _,
                        metadata_unit as _,
                    );
                    if result > 0 { Err(result) } else { Ok(()) }
                }
            }

            fn register_thread(
                &self,
                group_name: &std::ffi::CStr,
                name: &std::ffi::CStr,
            ) -> Result<ProfilerThreadId, ::std::os::raw::c_int> {
                unsafe {
                    let mut thread_id = std::mem::zeroed::<UnityProfilerThreadId>();

                    let result = self.interface().RegisterThread.expect("RegisterThread")(
                        &mut thread_id,
                        group_name.as_ptr(),
                        name.as_ptr(),
                    );
                    if result > 0 {
                        Err(result)
                    } else {
                        Ok(thread_id)
                    }
                }
            }

            fn unregister_thread(
                &self,
                thread_id: ProfilerThreadId,
            ) -> Result<(), ::std::os::raw::c_int> {
                unsafe {
                    let result =
                        self.interface().UnregisterThread.expect("UnregisterThread")(thread_id);
                    if result > 0 { Err(result) } else { Ok(()) }
                }
            }
        }
    };
}

impl_profiler!(UnityProfiler);
impl_profiler!(UnityProfilerV2);

define_unity_interface!(
    UnityProfilerV2,
    unity_native_plugin_sys::IUnityProfilerV2,
    0xB957E0189CB6A30B_u64,
    0x83CE589AE85B9068_u64
);

pub type ProfilerCounterStatePtrCallback = UnityProfilerCounterStatePtrCallback;

pub struct ProfilerCounter<T> {
    pub(crate) counter: *mut T,
}

impl<T> ProfilerCounter<T> {
    pub fn value(&self) -> &T {
        unsafe { &*self.counter }
    }

    pub fn value_mut(&mut self) -> &mut T {
        unsafe { &mut *self.counter }
    }
}

pub trait UnityProfilerV2Interface: UnityProfilerInterface {
    fn create_category(&self, name: &std::ffi::CStr, unused: u32) -> Option<ProfilerCategoryId>;

    /// # Safety
    /// `activate_func`/`deactivate_func` are called by Unity from arbitrary
    /// threads with the supplied `user_data`. The caller must ensure that
    /// `user_data` outlives the counter and is safe to access from those
    /// threads.
    #[allow(clippy::too_many_arguments)]
    unsafe fn create_counter_value(
        &self,
        category: ProfilerCategoryId,
        name: &std::ffi::CStr,
        flags: ProfilerMarkerFlags,
        value_type: ProfilerMarkerDataType,
        value_unit: ProfilerMarkerDataUnit,
        value_size: usize,
        counter_flags: ProfilerCounterFlags,
        activate_func: ProfilerCounterStatePtrCallback,
        deactivate_func: ProfilerCounterStatePtrCallback,
        user_data: *mut ::std::os::raw::c_void,
    ) -> *mut ::std::os::raw::c_void;

    /// # Safety
    /// `counter` must be a pointer obtained from [`create_counter_value`] on
    /// the same profiler instance and must still be live.
    unsafe fn flush_counter_value(&self, counter: *mut ::std::os::raw::c_void);

    /// # Safety
    /// See [`create_counter_value`].
    #[allow(clippy::too_many_arguments)]
    unsafe fn create_counter<T>(
        &self,
        category: ProfilerCategoryId,
        name: &std::ffi::CStr,
        flags: ProfilerMarkerFlags,
        value_type: ProfilerMarkerDataType,
        value_unit: ProfilerMarkerDataUnit,
        counter_flags: ProfilerCounterFlags,
        activate_func: ProfilerCounterStatePtrCallback,
        deactivate_func: ProfilerCounterStatePtrCallback,
        user_data: *mut ::std::os::raw::c_void,
    ) -> Option<ProfilerCounter<T>> {
        unsafe {
            let r = self.create_counter_value(
                category,
                name,
                flags,
                value_type,
                value_unit,
                std::mem::size_of::<T>(),
                counter_flags,
                activate_func,
                deactivate_func,
                user_data,
            );
            if !r.is_null() {
                Some(ProfilerCounter::<T> {
                    counter: r as *mut T,
                })
            } else {
                None
            }
        }
    }

    /// # Safety
    /// `counter` must wrap a live pointer originally obtained from
    /// [`create_counter`].
    unsafe fn flush_counter<T>(&self, counter: &mut ProfilerCounter<T>) {
        unsafe {
            self.flush_counter_value(counter.counter as *mut ::std::os::raw::c_void);
        }
    }
}

pub use UnityProfilerV2Interface as IUnityProfilerV2;

impl UnityProfilerV2Interface for UnityProfilerV2 {
    fn create_category(&self, name: &std::ffi::CStr, unused: u32) -> Option<ProfilerCategoryId> {
        unsafe {
            let mut category: UnityProfilerCategoryId = std::mem::zeroed();
            let r = self.interface().CreateCategory.expect("CreateCategory")(
                &mut category as *mut UnityProfilerCategoryId,
                name.as_ptr(),
                unused,
            );
            if r > 0 { Some(category) } else { None }
        }
    }

    #[allow(clippy::too_many_arguments)]
    unsafe fn create_counter_value(
        &self,
        category: ProfilerCategoryId,
        name: &std::ffi::CStr,
        flags: ProfilerMarkerFlags,
        value_type: ProfilerMarkerDataType,
        value_unit: ProfilerMarkerDataUnit,
        value_size: usize,
        counter_flags: ProfilerCounterFlags,
        activate_func: ProfilerCounterStatePtrCallback,
        deactivate_func: ProfilerCounterStatePtrCallback,
        user_data: *mut ::std::os::raw::c_void,
    ) -> *mut ::std::os::raw::c_void {
        unsafe {
            self.interface()
                .CreateCounterValue
                .expect("CreateCounterValue")(
                category,
                name.as_ptr(),
                flags.into(),
                value_type as u8,
                value_unit as u8,
                value_size,
                counter_flags.into(),
                activate_func,
                deactivate_func,
                user_data,
            )
        }
    }

    unsafe fn flush_counter_value(&self, counter: *mut ::std::os::raw::c_void) {
        unsafe {
            self.interface()
                .FlushCounterValue
                .expect("FlushCounterValue")(counter)
        }
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn emit_event_passes_contiguous_native_metadata() {
        use std::cell::RefCell;

        thread_local! {
            static CAPTURED_DATA: RefCell<Option<Vec<UnityProfilerMarkerData>>> = const {
                RefCell::new(None)
            };
        }

        unsafe extern "system" fn capture_event(
            _marker: *const UnityProfilerMarkerDesc,
            _event_type: UnityProfilerMarkerEventType,
            count: u16,
            data: *const UnityProfilerMarkerData,
        ) {
            let data = if count == 0 {
                &[]
            } else {
                unsafe { std::slice::from_raw_parts(data, usize::from(count)) }
            };
            CAPTURED_DATA.set(Some(data.to_vec()));
        }

        let interface = unity_native_plugin_sys::IUnityProfiler {
            EmitEvent: Some(capture_event),
            ..Default::default()
        };
        let profiler = UnityProfiler::new(std::ptr::from_ref(&interface).cast());
        let marker = ProfilerMarkerDesc {
            native: std::ptr::null(),
        };
        let int_bytes = 42i32.to_ne_bytes();
        let id_bytes = 0x1234_5678_9abc_def0u64.to_ne_bytes();
        let metadata = [
            ProfilerMarkerData::new(ProfilerMarkerDataType::Int32, &int_bytes),
            ProfilerMarkerData::new(ProfilerMarkerDataType::EntityId, &id_bytes),
        ];

        for count in 0..=metadata.len() {
            let event_data = &metadata[..count];
            profiler.emit_event(&marker, ProfilerMarkerEventType::Single, event_data);
            let captured = CAPTURED_DATA.take().expect("EmitEvent was called");

            assert_eq!(captured.len(), event_data.len());
            for (native, data) in captured.iter().zip(event_data) {
                assert_eq!(native.type_, data.data_type() as u8);
                assert_eq!(native.size as usize, data.data().len());
                assert_eq!(native.ptr, data.data().as_ptr().cast());
            }
        }
    }

    #[test]
    fn flags_test() {
        assert_eq!(
            ::std::mem::size_of::<ProfilerMarkerFlags>(),
            ::std::mem::size_of::<unity_native_plugin_sys::UnityProfilerMarkerFlags>()
        );

        let f = [
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagScriptUser,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagScriptInvoke,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagScriptEnterLeave,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagAvailabilityEditor,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagAvailabilityNonDev,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagWarning,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagVerbosityDebug,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagVerbosityInternal,
            unity_native_plugin_sys::UnityProfilerMarkerFlag__kUnityProfilerMarkerFlagVerbosityAdvanced,
        ];

        let f2 = [
            ProfilerMarkerFlag::ScriptUser,
            ProfilerMarkerFlag::ScriptInvoke,
            ProfilerMarkerFlag::ScriptEnterLeave,
            ProfilerMarkerFlag::AvailabilityEditor,
            ProfilerMarkerFlag::AvailabilityNonDev,
            ProfilerMarkerFlag::Warning,
            ProfilerMarkerFlag::VerbosityDebug,
            ProfilerMarkerFlag::VerbosityInternal,
            ProfilerMarkerFlag::VerbosityAdvanced,
        ];

        for i in 0..f.len() {
            assert!(ProfilerMarkerFlags::from(f[i] as u16).has_flag(f2[i]));
            assert_eq!(ProfilerMarkerFlags::new(f2[i]).unset_flag(f2[i]).flag, 0);
        }
    }
}
