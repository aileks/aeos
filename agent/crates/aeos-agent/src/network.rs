use std::net::Ipv4Addr;
use windows::{
    Networking::{
        Connectivity::{NetworkConnectivityLevel, NetworkInformation},
        HostNameType,
    },
    Win32::Foundation::E_POINTER,
    core::GUID,
};

pub fn internet_address() -> crate::Result<Option<Ipv4Addr>> {
    crate::join_multithreaded_apartment()?;
    let profile = match NetworkInformation::GetInternetConnectionProfile() {
        Ok(profile) => profile,
        // Windows returns a null profile when no connection is available.
        Err(error) if error.code() == E_POINTER => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    if profile.GetNetworkConnectivityLevel()? != NetworkConnectivityLevel::InternetAccess {
        return Ok(None);
    }
    let adapter = profile.NetworkAdapter()?.NetworkAdapterId()?;
    let addresses = NetworkInformation::GetHostNames()?
        .into_iter()
        .filter_map(|host| {
            if host.Type().ok()? != HostNameType::Ipv4 {
                return None;
            }
            let id = host
                .IPInformation()
                .ok()?
                .NetworkAdapter()
                .ok()?
                .NetworkAdapterId()
                .ok()?;
            let address = String::from_utf16(&host.CanonicalName().ok()?).ok()?;
            Some((id, address.parse().ok()?))
        });
    Ok(adapter_address(adapter, addresses))
}

fn adapter_address(
    adapter: GUID,
    addresses: impl IntoIterator<Item = (GUID, Ipv4Addr)>,
) -> Option<Ipv4Addr> {
    addresses.into_iter().find_map(|(id, ip)| {
        (id == adapter && !ip.is_loopback() && !ip.is_link_local() && !ip.is_unspecified())
            .then_some(ip)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_internet_adapters_address_is_shown() {
        let ethernet = GUID::from_u128(1);
        let wsl = GUID::from_u128(2);
        let lan = Ipv4Addr::new(172, 26, 1, 23);
        let addresses = [
            (wsl, Ipv4Addr::new(172, 26, 0, 1)),
            (ethernet, Ipv4Addr::new(169, 254, 1, 2)),
            (ethernet, lan),
        ];
        assert_eq!(adapter_address(ethernet, addresses), Some(lan));
        assert_eq!(
            adapter_address(ethernet, addresses[..2].iter().copied()),
            None
        );
    }
}
