#![feature(prelude_import)]
extern crate std;
#[prelude_import]
use std::prelude::rust_2021::*;
use verus_state_machines_macros::tokenized_state_machine;
use vstd::prelude::*;
#[allow(unused_parens)]
pub mod X {
    use super::*;
    use ::vstd::tokens::ValueToken;
    use ::vstd::tokens::KeyValueToken;
    use ::vstd::tokens::CountToken;
    use ::vstd::tokens::MonotonicCountToken;
    use ::vstd::tokens::ElementToken;
    use ::vstd::tokens::SimpleToken;
    pub struct State {
        pub counter: int,
    }
    #[allow(non_camel_case_types)]
    pub enum Step {
        dummy_to_use_type_params(State),
    }
    #[allow(non_camel_case_types)]
    pub enum Config {
        dummy_to_use_type_params(State),
    }
    pub mod show {
        use super::*;
    }
    pub mod take_step {
        use super::*;
    }
    impl counter {}
    impl ::vstd::tokens::ValueToken<int> for counter {}
    impl ::vstd::tokens::UniqueValueToken<int> for counter {}
    mod __verus_sm_private_structs {
        use super::*;
        #[allow(non_camel_case_types)]
        pub struct Instance {
            send_sync: ::vstd::state_machine_internal::SyncSendIfSyncSend<()>,
            state: ::core::option::Option<::vstd::prelude::Ghost<State>>,
            location: ::vstd::prelude::int,
        }
        #[allow(non_camel_case_types)]
        pub struct counter {
            dummy_instance: Instance,
            no_copy: ::vstd::state_machine_internal::NoCopy,
        }
    }
    pub use self::__verus_sm_private_structs::{Instance, counter};
    impl Instance {
        pub fn id(&self) -> ::vstd::tokens::InstanceId {
            ::core::panicking::panic("not implemented")
        }
    }
    impl ::core::clone::Clone for Instance {
        fn clone(&self) -> Self {
            ::core::panicking::panic("not implemented");
        }
    }
    impl ::core::marker::Copy for Instance {}
    impl State {}
}
fn main() {}
