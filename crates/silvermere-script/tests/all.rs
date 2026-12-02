//! Every integration test of silvermere-script is a module of this one test binary (T-129), so
//! the crate's dependency graph is linked once rather than once per file. A new test file
//! goes in the list below.

mod armsman_weapons;
mod budget;
mod define;
mod host;
mod load;
mod memory;
mod random;
mod sandbox;
mod support;
mod war_mage;
