mod file_release;
mod lsb_release;

use std::path::Path;

use log::trace;

use crate::{architecture, bitness, Info, Type};

pub fn current_platform() -> Info {
    trace!("linux::current_platform is called");

    let mut info = detect("/", lsb_release::get);
    info.bitness = bitness::get();
    info.architecture = architecture::get();

    trace!("Returning {:?}", info);
    info
}

fn detect(root: &str, fallback: impl FnOnce() -> Option<Info>) -> Info {
    let mut info = file_release::get(root)
        .or_else(fallback)
        .unwrap_or_else(|| Info::with_type(Type::Linux));

    // Both sources can report Debian for these derivatives.
    if info.os_type == Type::Debian {
        let root = Path::new(root);
        if root.join("etc/rpi-issue").exists() {
            info.os_type = Type::Raspbian;
        } else if root.join("etc/apt/sources.list.d/parrot.list").exists() {
            info.os_type = Type::Parrot;
        }
    }

    info
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognized_release_skips_lsb_release() {
        let info = detect("src/linux/tests/FedoraWSL", || {
            panic!("unexpected lsb_release")
        });
        assert_eq!(info.os_type(), Type::Fedora);
    }

    #[test]
    fn missing_or_unrecognized_release_uses_lsb_release() {
        for root in ["src/linux/tests/Missing", "src/linux/tests/Unknown"] {
            let info = detect(root, || Some(Info::with_type(Type::Gentoo)));
            assert_eq!(info.os_type(), Type::Gentoo);
            assert_eq!(detect(root, || None).os_type(), Type::Linux);
        }
    }

    #[test]
    fn debian_derivatives() {
        let info = detect("src/linux/tests/ParrotLegacy", || None);
        assert_eq!(info.os_type(), Type::Parrot);

        let info = detect("src/linux/tests/RaspberryPi", || {
            Some(Info::with_type(Type::Debian))
        });
        assert_eq!(info.os_type(), Type::Raspbian);
    }

    #[test]
    fn os_type() {
        let version = current_platform();
        match version.os_type() {
            Type::AlmaLinux
            | Type::Alpaquita
            | Type::Alpine
            | Type::ALTLinux
            | Type::Amazon
            | Type::AOSC
            | Type::Arch
            | Type::Artix
            | Type::AzureLinux
            | Type::Bazzite
            | Type::Bluefin
            | Type::CachyOS
            | Type::CentOS
            | Type::Debian
            | Type::Elementary
            | Type::EndeavourOS
            | Type::Fedora
            | Type::Garuda
            | Type::Gentoo
            | Type::Kali
            | Type::KDENeon
            | Type::Linux
            | Type::Mabox
            | Type::Manjaro
            | Type::Mariner
            | Type::NixOS
            | Type::Nobara
            | Type::Uos
            | Type::OpenCloudOS
            | Type::openEuler
            | Type::openSUSE
            | Type::OracleLinux
            | Type::Parrot
            | Type::PikaOS
            | Type::Pop
            | Type::Raspbian
            | Type::Redhat
            | Type::RedHatEnterprise
            | Type::RockyLinux
            | Type::Solus
            | Type::SUSE
            | Type::Ubuntu
            | Type::Ultramarine
            | Type::Void
            | Type::Zorin
            | Type::Mint => (),
            os_type => {
                panic!("Unexpected OS type: {}", os_type);
            }
        }
    }
}
