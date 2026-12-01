mod base_url;
mod create;
mod delete;

mod fabric;
mod paper;
mod vanilla;

use std::{ops::Deref, str::FromStr};

use bitcode::{Decode, Encode};
use derive_more::{Display, From};

pub use create::Creator;
pub use delete::delete;

#[derive(Clone, Debug, Decode, Display, Encode, From)]
pub struct Version(String);

impl Deref for Version {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

#[derive(Clone, Copy, Debug, Decode, Default, Display, Encode)]
pub enum ServerSoftwareType {
    #[display("fabric")]
    Fabric,
    #[display("paper")]
    Paper,
    #[display("purpur")]
    Purpur,
    #[default]
    #[display("vanilla")]
    Vanilla,
}

impl FromStr for ServerSoftwareType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "fabric" => Self::Fabric,
            "paper" => Self::Paper,
            "purpur" => Self::Purpur,
            "vanilla" => Self::Vanilla,
            _ => return Err(()),
        })
    }
}
