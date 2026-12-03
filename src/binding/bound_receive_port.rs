//! A Receive Port of a bound Application, with the Receive Locations at it
//! a node takes, as designed (ADR-0064): what the node's receive stage
//! starts them by.

use serde::{Deserialize, Serialize};

use crate::port::{self, DesignedReceiveLocation};

/// A Receive Port of a bound Application, with the Receive Locations at it
/// this node takes, as designed: their depth.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundReceivePort {
    /// The Application that declares it.
    pub application: String,
    pub name: String,
    /// The Correlation its Streams are spread over end to end, where
    /// it names one (`crate::correlation`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation: Option<String>,
    /// Whether its Receive Locations may take large Messages
    /// ([`port::ALLOW_LARGE_MESSAGE`]).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_large_message: bool,
    pub receive_locations: Vec<DesignedReceiveLocation>,
}

impl BoundReceivePort {
    /// Whether its Receive Location `location` takes large Messages
    /// ([`port::receives_large`]).
    #[must_use]
    pub fn takes_large(&self, location: &str) -> bool {
        self.receive_locations.iter().any(|design| {
            design.name == location && port::receives_large(self.allow_large_message, design)
        })
    }
}
