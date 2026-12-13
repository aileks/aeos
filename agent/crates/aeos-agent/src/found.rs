//! What is on this PC, which decides the Phase 5 changes Aeos offers.

use crate::Result;
use aeos_agent_core::debloat::Found;
use std::{env, path::Path, sync::OnceLock};
use windows::{
    Win32::System::{Com::*, Rpc::*, Wmi::*},
    core::BSTR,
};
use windows_registry::LOCAL_MACHINE;

pub fn found() -> Found {
    Found {
        edge: installed(&[
            (
                "ProgramFiles(x86)",
                r"Microsoft\Edge\Application\msedge.exe",
            ),
            ("ProgramFiles", r"Microsoft\Edge\Application\msedge.exe"),
        ]),
        recall: has_recall(),
        onedrive: installed(&[
            ("LOCALAPPDATA", r"Microsoft\OneDrive\OneDrive.exe"),
            ("ProgramFiles", r"Microsoft OneDrive\OneDrive.exe"),
            ("ProgramFiles(x86)", r"Microsoft OneDrive\OneDrive.exe"),
        ]),
    }
}

fn installed(places: &[(&str, &str)]) -> bool {
    places.iter().any(|(variable, file)| {
        env::var_os(variable).is_some_and(|folder| Path::new(&folder).join(file).is_file())
    })
}

/// Windows lists Recall as an optional feature only on PCs that can run it. Asked once per
/// agent run, because the query takes a moment.
fn has_recall() -> bool {
    static RECALL: OnceLock<bool> = OnceLock::new();
    *RECALL.get_or_init(|| query_recall().unwrap_or(false))
}

fn query_recall() -> Result<bool> {
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER)?;
        let services = locator.ConnectServer(
            &BSTR::from(r"ROOT\CIMV2"),
            &BSTR::new(),
            &BSTR::new(),
            &BSTR::new(),
            0,
            &BSTR::new(),
            None,
        )?;
        CoSetProxyBlanket(
            &services,
            RPC_C_AUTHN_WINNT,
            RPC_C_AUTHZ_NONE,
            None,
            RPC_C_AUTHN_LEVEL_CALL,
            RPC_C_IMP_LEVEL_IMPERSONATE,
            None,
            EOAC_NONE,
        )?;
        let rows = services.ExecQuery(
            &BSTR::from("WQL"),
            &BSTR::from("SELECT Name FROM Win32_OptionalFeature WHERE Name = 'Recall'"),
            WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
            None,
        )?;
        let mut row = [None];
        let mut count = 0;
        rows.Next(WBEM_INFINITE, &mut row, &mut count).ok()?;
        Ok(count > 0)
    }
}

/// Windows turns diagnostic data fully off only on Enterprise and Education. Other editions
/// treat the same policy as "Required".
pub fn diagnostic_data_can_be_off() -> bool {
    LOCAL_MACHINE
        .open(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_string("EditionID"))
        .is_ok_and(|edition| edition.starts_with("Enterprise") || edition.starts_with("Education"))
}
