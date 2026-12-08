use verus_state_machines_macros::tokenized_state_machine;
use vstd::prelude::*;

verus! {

tokenized_state_machine!{
    X {
        fields {
            #[sharding(variable)]
            pub counter: int,
        }
    }
}

} // verus!
fn main() {}
