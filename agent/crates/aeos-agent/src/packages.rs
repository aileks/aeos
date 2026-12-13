//! Store apps removed and registered again for the current account through the WinRT
//! PackageManager.

use crate::Result;
use windows::{
    Foundation::Collections::IIterable,
    Management::Deployment::{DeploymentOptions, DeploymentResult, PackageManager},
    core::HSTRING,
};

/// The full name of the package installed for the current account, if any.
pub fn installed(family: &str) -> Result<Option<HSTRING>> {
    let manager = PackageManager::new()?;
    // An empty security ID means the current account.
    let packages = manager
        .FindPackagesByUserSecurityIdPackageFamilyName(&HSTRING::new(), &HSTRING::from(family))?;
    match packages.into_iter().next() {
        Some(package) => Ok(Some(package.Id()?.FullName()?)),
        None => Ok(None),
    }
}

pub fn remove(family: &str) -> Result<()> {
    let Some(full_name) = installed(family)? else {
        return Ok(());
    };
    let result = PackageManager::new()?
        .RemovePackageAsync(&full_name)?
        .join()?;
    check(&result)
}

/// Works only while Windows still holds the package, for example for another account.
/// Otherwise the shell sends the user to the Microsoft Store.
pub fn register(family: &str) -> Result<()> {
    let result = PackageManager::new()?
        .RegisterPackageByFamilyNameAndOptionalPackagesAsync(
            &HSTRING::from(family),
            None::<&IIterable<HSTRING>>,
            DeploymentOptions::None,
            None,
            None::<&IIterable<HSTRING>>,
        )?
        .join()?;
    check(&result)
}

fn check(result: &DeploymentResult) -> Result<()> {
    let code = result.ExtendedErrorCode()?;
    if code.is_ok() {
        return Ok(());
    }
    let text = result.ErrorText()?;
    Err(format!("{} ({code})", text.to_string_lossy().trim()).into())
}
