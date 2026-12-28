//! Lets an editor debug a program of the machine, with the Debug Adapter
//! Protocol over TCP (ADR 0192).

pub mod json;
mod server;
mod talk;
pub mod wire;

pub use server::Server;
pub use talk::Talk;
