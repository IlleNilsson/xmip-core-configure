//! Which destination and which Receive Location take large Messages: the
//! rules a design, a binding and routing ask of the switch
//! [`super::ALLOW_LARGE_MESSAGE`] (open problem 256).

use route::Subscriber;

use super::{DesignedReceiveLocation, DesignedSendPort};
use crate::application::SendPortGroup;

/// Whether `destination` takes large Messages, among `send_ports` and
/// `groups`: a Send Port switched on, or a Send Port Group of one Port at
/// least, every Port in it switched on. A Work Process takes none (open
/// problem 256): routing sends a Message over the node's ceiling only
/// where this holds.
#[must_use]
pub fn takes_large(
    destination: &Subscriber,
    send_ports: &[DesignedSendPort],
    groups: &[SendPortGroup],
) -> bool {
    let port = |name: &str| {
        send_ports
            .iter()
            .any(|port| port.name == name && port.allow_large_message)
    };
    match destination {
        Subscriber::SendPort(name) => port(name),
        Subscriber::SendGroup(name) => {
            groups
                .iter()
                .find(|group| &group.name == name)
                .is_some_and(|group| {
                    !group.send_ports.is_empty() && group.send_ports.iter().all(|one| port(one))
                })
        }
        Subscriber::WorkProcess(_) => false,
    }
}

/// Whether the Receive Location `location` takes large Messages at a
/// Receive Port that says `port` of them: only where both say so, the one
/// rule a design and a binding ask (open problem 256).
#[must_use]
pub const fn receives_large(port: bool, location: &DesignedReceiveLocation) -> bool {
    port && location.allow_large_message
}
