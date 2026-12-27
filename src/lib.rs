pub mod arena;
pub mod flow;
pub mod garage;
pub mod ime;
pub mod parts;
pub mod sim;
pub mod tutorial;

#[cfg(test)]
#[path = "../tests/support/mod.rs"]
mod test_designs;

#[cfg(test)]
extern crate self as mech_designer;
