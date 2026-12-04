mod environment;
mod error;
mod git;
mod output;
mod paths;
mod query;

pub use environment::{LOCAL, POLICY, detach, detached};
pub use error::Error;
pub use git::Git;
pub use output::Reply;
pub use paths::{Change, Status};
pub use query::Source;

pub const CONTRACT: &str = include_str!("../contract.json");
