#![no_main]
#![no_std]

use log::info;
use uefi::prelude::*;
use sha2::Digest;

#[entry]
fn main() -> Status {
    uefi::helpers::init().unwrap();

    info!("check: {:x?}", sha2::Sha256::digest(b"foobar"));

    Status::SUCCESS
}
