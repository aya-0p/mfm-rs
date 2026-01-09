use crate::internal::tokenizer::*;
use crate::node::root::*;

mod internal;
mod node;

fn main() {
    let input = String::from("__あいうえ__");
    println!("{}", input);
    let tks = tokenize_all(input);
    let nodes = parse_max(tks, |_| true);
    println!("{:?}", nodes);
}
