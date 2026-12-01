//! This Mac's network addresses (P68: the Host Name the camera uploads to).

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The addresses of every interface that is up, not loopback and not IPv6 link-local
/// (`getifaddrs`). Empty when there is no network.
pub fn local_addresses() -> Vec<IpAddr> {
    let mut found = Vec::new();
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: `getifaddrs` fills `head` with a list this function frees with `freeifaddrs`;
    // every node and its `ifa_addr` are read only while the list is alive.
    unsafe {
        if libc::getifaddrs(&mut head) != 0 {
            return found;
        }
        let mut node = head;
        while !node.is_null() {
            let entry = &*node;
            node = entry.ifa_next;
            let up = entry.ifa_flags & (libc::IFF_UP as u32) != 0;
            let loopback = entry.ifa_flags & (libc::IFF_LOOPBACK as u32) != 0;
            if !up || loopback || entry.ifa_addr.is_null() {
                continue;
            }
            let address = match i32::from((*entry.ifa_addr).sa_family) {
                libc::AF_INET => {
                    let sin = &*(entry.ifa_addr as *const libc::sockaddr_in);
                    IpAddr::V4(Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr)))
                }
                libc::AF_INET6 => {
                    let sin6 = &*(entry.ifa_addr as *const libc::sockaddr_in6);
                    let v6 = Ipv6Addr::from(sin6.sin6_addr.s6_addr);
                    if v6.is_unicast_link_local() {
                        continue;
                    }
                    IpAddr::V6(v6)
                }
                _ => continue,
            };
            if !found.contains(&address) {
                found.push(address);
            }
        }
        libc::freeifaddrs(head);
    }
    found
}

/// One interface that is up with an IPv4 address (CR5 LM3: `via` and the `wired=` list).
/// Only its name is ever logged, never its address.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interface {
    pub name: String,
    pub ipv4: Ipv4Addr,
    pub netmask: Ipv4Addr,
    pub loopback: bool,
    /// Its `AF_LINK` entry has `sdl_type == IFT_ETHER` (on macOS the Wi-Fi interface too).
    pub ethernet: bool,
    pub running: bool,
}

/// Every interface that is up with an IPv4 address, in `getifaddrs` order (an interface with
/// several IPv4 addresses appears once per address). Empty when there is no network.
pub fn interfaces() -> Vec<Interface> {
    let mut found = Vec::new();
    let mut ether_names: Vec<String> = Vec::new();
    let mut head: *mut libc::ifaddrs = std::ptr::null_mut();
    // SAFETY: as in `local_addresses`; names are copied out while the list is alive.
    unsafe {
        if libc::getifaddrs(&mut head) != 0 {
            return found;
        }
        let mut node = head;
        while !node.is_null() {
            let entry = &*node;
            node = entry.ifa_next;
            if entry.ifa_addr.is_null() || entry.ifa_name.is_null() {
                continue;
            }
            let name = std::ffi::CStr::from_ptr(entry.ifa_name)
                .to_string_lossy()
                .into_owned();
            let flags = entry.ifa_flags;
            match i32::from((*entry.ifa_addr).sa_family) {
                #[cfg(target_os = "macos")]
                libc::AF_LINK => {
                    const IFT_ETHER: u8 = 0x06;
                    let sdl = &*(entry.ifa_addr as *const libc::sockaddr_dl);
                    if sdl.sdl_type == IFT_ETHER && !ether_names.contains(&name) {
                        ether_names.push(name);
                    }
                }
                libc::AF_INET => {
                    if flags & (libc::IFF_UP as u32) == 0 {
                        continue;
                    }
                    let sin = &*(entry.ifa_addr as *const libc::sockaddr_in);
                    let netmask = if entry.ifa_netmask.is_null() {
                        Ipv4Addr::UNSPECIFIED
                    } else {
                        let mask = &*(entry.ifa_netmask as *const libc::sockaddr_in);
                        Ipv4Addr::from(u32::from_be(mask.sin_addr.s_addr))
                    };
                    found.push(Interface {
                        name,
                        ipv4: Ipv4Addr::from(u32::from_be(sin.sin_addr.s_addr)),
                        netmask,
                        loopback: flags & (libc::IFF_LOOPBACK as u32) != 0,
                        ethernet: false,
                        running: flags & (libc::IFF_RUNNING as u32) != 0,
                    });
                }
                _ => {}
            }
        }
        libc::freeifaddrs(head);
    }
    for interface in &mut found {
        interface.ethernet = ether_names.contains(&interface.name);
    }
    found
}
