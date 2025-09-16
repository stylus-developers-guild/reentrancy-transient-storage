#![cfg_attr(not(any(test, feature = "export-abi")), no_std)]

#[macro_use]
extern crate alloc;

use alloc::vec::Vec;

use stylus_sdk::{alloy_primitives::U256, prelude::*};

#[entrypoint]
#[storage]
struct TStoreExample;

/// Declare that `Counter` is a contract with the following external methods.
#[public]
impl TStoreExample {}
