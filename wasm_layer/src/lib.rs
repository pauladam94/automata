use automata::automata::Automata;
use wasm_macro::*;

// Only necessary when using cbor for passing arguments.
use ciborium::{de::from_reader, ser::into_writer};


initiate_protocol!();

#[wasm_func]
pub fn inverse(init : &[u8], args: &[u8], fin: &[u8]) -> Vec<u8> {
    // let mut automata = Automata::from((init, args, fin));
    // automata.inverse();

    return vec![234, 2, 1, 68];
}

