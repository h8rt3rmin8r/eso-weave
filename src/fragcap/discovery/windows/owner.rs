//! Verify the exact protected account and SYSTEM policy that Fragcap publishes.

use std::ffi::{c_void, CStr, CString};
use std::fs::File;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{LocalFree, ERROR_SUCCESS};
use windows_sys::Win32::Security::Authorization::{
    ConvertSecurityDescriptorToStringSecurityDescriptorA, ConvertSidToStringSidA,
    ConvertStringSecurityDescriptorToSecurityDescriptorA, GetSecurityInfo, SDDL_REVISION_1,
    SE_FILE_OBJECT,
};
use windows_sys::Win32::Security::{
    GetTokenInformation, TokenUser, DACL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION,
    SECURITY_MAX_SID_SIZE, TOKEN_QUERY, TOKEN_USER,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

const POLICY: u32 = OWNER_SECURITY_INFORMATION | DACL_SECURITY_INFORMATION;

struct Local(*mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: only owned, LocalFree-compatible security API outputs enter Local.
        unsafe { LocalFree(self.0) };
    }
}

fn expected() -> Option<Local> {
    let mut token = null_mut();
    // SAFETY: the process pseudo-handle is borrowed. A successful call returns
    // a query-only token handle, transferred once into OwnedHandle.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return None;
    }
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    #[repr(C)]
    struct User {
        user: TOKEN_USER,
        sid: [u8; SECURITY_MAX_SID_SIZE as usize],
    }
    let mut info = std::mem::MaybeUninit::<User>::uninit();
    let mut used = 0;
    // SAFETY: the buffer is aligned for TOKEN_USER and includes room for a
    // maximum-sized SID. Only the initialized header is accessed on success.
    if unsafe {
        GetTokenInformation(
            token.as_raw_handle(),
            TokenUser,
            info.as_mut_ptr().cast(),
            size_of::<User>() as u32,
            &mut used,
        )
    } == 0
    {
        return None;
    }
    let mut sid = null_mut();
    // SAFETY: the SID remains inside info until conversion finishes. Only ASCII
    // SID and security descriptor syntax crosses these ANSI interfaces.
    if unsafe { ConvertSidToStringSidA((*info.as_ptr()).user.User.Sid, &mut sid) } == 0 {
        return None;
    }
    let sid = Local(sid.cast());
    let sid = unsafe { CStr::from_ptr(sid.0.cast()) }.to_str().ok()?;
    let policy = CString::new(format!("O:{sid}D:P(A;OICI;FA;;;{sid})(A;OICI;FA;;;SY)")).ok()?;
    let mut result = null_mut();
    // SAFETY: policy is NUL-terminated and the output is released by Local.
    let ok = unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorA(
            policy.as_ptr().cast(),
            SDDL_REVISION_1,
            &mut result,
            null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    Some(Local(result))
}

fn normalized(descriptor: &Local) -> Option<Vec<u8>> {
    let mut value = null_mut();
    // SAFETY: descriptor came from a successful Windows security API. The
    // returned string is NUL-terminated and copied before releasing its owner.
    if unsafe {
        ConvertSecurityDescriptorToStringSecurityDescriptorA(
            descriptor.0,
            SDDL_REVISION_1,
            POLICY,
            &mut value,
            null_mut(),
        )
    } == 0
    {
        return None;
    }
    let text = Local(value.cast());
    Some(
        unsafe { CStr::from_ptr(text.0.cast()) }
            .to_bytes()
            .to_owned(),
    )
}

pub(super) fn verify(directory: &File) -> Option<()> {
    let mut actual = null_mut();
    // SAFETY: the pinned directory handle stays open until the check completes.
    // The descriptor owns all requested data, so separate outputs are omitted.
    if unsafe {
        GetSecurityInfo(
            directory.as_raw_handle(),
            SE_FILE_OBJECT,
            POLICY,
            null_mut(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut actual,
        )
    } != ERROR_SUCCESS
    {
        return None;
    }
    let actual = Local(actual);
    (normalized(&actual)? == normalized(&expected()?)?).then_some(())
}

#[cfg(test)]
pub(super) fn create_fixture(path: &std::path::Path) {
    use windows_sys::Win32::Security::SECURITY_ATTRIBUTES;
    use windows_sys::Win32::Storage::FileSystem::CreateDirectoryW;
    let descriptor = expected().unwrap();
    let attributes = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: descriptor.0,
        bInheritHandle: 0,
    };
    // SAFETY: only called in an isolated tempdir. Both arguments live through the call.
    assert_ne!(
        unsafe { CreateDirectoryW(super::wide(path).as_ptr(), &attributes) },
        0
    );
}
