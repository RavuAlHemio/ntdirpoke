#![allow(non_camel_case_types)]
#![allow(non_snake_case)]


use std::ffi::c_void;


// wchar_t = u16
// (https://learn.microsoft.com/en-us/cpp/build/reference/zc-wchar-t-wchar-t-is-native-type)
type WCHAR = u16;
type PWSTR = *mut WCHAR;
type PVOID = *mut c_void;
type ULONG = u32;
type PULONG = *mut ULONG;


/// A structure representing a Unicode string buffer.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(C)]
pub(super) struct UNICODE_STRING {
    /// The length of the string currently stored in the buffer, in bytes.
    pub length: u16,

    /// The size of the buffer, i.e. the maximum length of a string that may be stored in it, in
    /// bytes.
    pub maximum_length: u16,

    /// A pointer to the buffer itself.
    pub buffer: PWSTR,
}
impl UNICODE_STRING {
    pub fn to_string(&self) -> String {
        let u16_slice = unsafe {
            core::slice::from_raw_parts(
                self.buffer,
                usize::from(self.length) / core::mem::size_of::<u16>(),
            )
        };
        String::from_utf16(u16_slice)
            .expect("failed to decode string as UTF-16")
    }
}


#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(C)]
pub(super) struct OwnedUnicodeString {
    pub characters: Vec<u16>,
}
impl OwnedUnicodeString {
    pub fn as_unicode_string<'a>(&'a mut self) -> UNICODE_STRING {
        let length = (self.characters.len() * core::mem::size_of::<u16>()).try_into().unwrap();
        UNICODE_STRING {
            length,
            maximum_length: length,
            buffer: self.characters.as_mut_ptr(),
        }
    }
}
impl From<&str> for OwnedUnicodeString {
    fn from(value: &str) -> Self {
        let characters = value.encode_utf16().collect();
        Self {
            characters,
        }
    }
}

/// A structure representing an entry in a directory.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
#[repr(C)]
pub(super) struct OBJECT_DIRECTORY_INFORMATION {
    pub object_name: UNICODE_STRING,
    pub object_type_name: UNICODE_STRING,
}


// NTSYSAPI = __declspec(dllimport)
// NTAPI = __stdcall
pub(super) type HANDLE = *mut c_void;
type PHANDLE = *mut HANDLE;
pub(super) type NTSTATUS = i32;
type ACCESS_MASK = u32;
type OBJECT_ATTRIBUTE_FLAGS = u32;
type SECURITY_DESCRIPTOR = c_void;
type SECURITY_QUALITY_OF_SERVICE = c_void;

pub(super) const STATUS_SUCCESS: NTSTATUS = 0x0000_0000;
pub(super) const STATUS_NO_MORE_ENTRIES: NTSTATUS = -0x7FFF_FFE6;

pub(super) const DIRECTORY_QUERY: ACCESS_MASK = 0x0001;
pub(super) const DIRECTORY_TRAVERSE: ACCESS_MASK = 0x0002;
pub(super) const DIRECTORY_CREATE_OBJECT: ACCESS_MASK = 0x0004;
pub(super) const DIRECTORY_CREATE_SUBDIRECTORY: ACCESS_MASK = 0x0008;
pub(super) const STANDARD_RIGHTS_REQUIRED: ACCESS_MASK = 0x000F_0000;
pub(super) const DIRECTORY_ALL_ACCESS: ACCESS_MASK = STANDARD_RIGHTS_REQUIRED | 0xF;

pub(super) const OBJ_INHERIT: OBJECT_ATTRIBUTE_FLAGS = 0x2;
pub(super) const OBJ_PERMANENT: OBJECT_ATTRIBUTE_FLAGS = 0x10;
pub(super) const OBJ_EXCLUSIVE: OBJECT_ATTRIBUTE_FLAGS = 0x20;
pub(super) const OBJ_CASE_INSENSITIVE: OBJECT_ATTRIBUTE_FLAGS = 0x40;
pub(super) const OBJ_OPENIF: OBJECT_ATTRIBUTE_FLAGS = 0x80;
pub(super) const OBJ_OPENLINK: OBJECT_ATTRIBUTE_FLAGS = 0x100;
pub(super) const OBJ_KERNEL_HANDLE: OBJECT_ATTRIBUTE_FLAGS = 0x200;
pub(super) const OBJ_FORCE_ACCESS_CHECK: OBJECT_ATTRIBUTE_FLAGS = 0x400;
pub(super) const OBJ_IGNORE_IMPERSONATED_DEVICEMAP: OBJECT_ATTRIBUTE_FLAGS = 0x800;
pub(super) const OBJ_DONT_REPARSE: OBJECT_ATTRIBUTE_FLAGS = 0x1000;
pub(super) const OBJ_VALID_ATTRIBUTES: OBJECT_ATTRIBUTE_FLAGS = 0x1ff2;

#[derive(Clone, Copy)]
#[repr(C)]
pub(super) struct OBJECT_ATTRIBUTES {
    pub Length: u32,
    pub RootDirectory: HANDLE,
    pub ObjectName: *const UNICODE_STRING,
    pub Attributes: OBJECT_ATTRIBUTE_FLAGS,
    pub SecurityDescriptor: *const SECURITY_DESCRIPTOR,
    pub SecurityQualityOfService: *const SECURITY_QUALITY_OF_SERVICE,
}
impl Default for OBJECT_ATTRIBUTES {
    fn default() -> Self {
        unsafe { core::mem::zeroed() }
    }
}

#[link(name = "ntdll")]
extern "system" {
    pub(super) fn NtOpenDirectoryObject(
        directory_object_handle: PHANDLE,
        desired_access: ACCESS_MASK,
        object_attributes: *mut OBJECT_ATTRIBUTES,
    ) -> NTSTATUS;

    pub(super) fn NtQueryDirectoryObject(
        DirectoryHandle: HANDLE,
        Buffer: PVOID,
        Length: ULONG,
        ReturnSingleEntry: bool,
        RestartScan: bool,
        Context: PULONG,
        ReturnLength: PULONG,
    ) -> NTSTATUS;

    pub(super) fn NtClose(
        handle: HANDLE,
    ) -> NTSTATUS;

    pub(super) fn RtlNtStatusToDosError(
        status: NTSTATUS,
    ) -> ULONG;
}
