//! The roster (XenoNet's network reference, section 3): the signed chain of a
//! network's hosts and their keys (`network/roster-entry/v2`), and who may
//! sign what. It is `xenolib-log`'s chain under the network's policy
//! (`xenolib_log::network`, where the table of rules is); this module names
//! it for the rest of the network, and its errors are `NetError`s through
//! `From`.

pub use xenolib_log::chain::{ChainError, Offered, Signature, MAX_SIGNERS};
pub use xenolib_log::network::{
    found, is_relay_url, needs_approval, Body, Entry, GatewayAt, HostRef, Member, NetworkPolicy, Op, Removal, Roster, Settings, Start, View, Wake, ADDRESS_MAX, ADMIT,
    MAX_MAILBOXES, MAX_RELAYS, ROSTER_TAG, WIDEN,
};

#[cfg(test)]
mod tests {
    use crate::codec::is_network_id;
    use xenolib_model::ids::is_host_id;

    #[test]
    fn the_roster_reads_ids_as_the_rest_of_the_network_does() {
        // xenolib-log keeps its own copies of these two rules, since it
        // doesn't depend on the model or the network crate.
        for id in ["studio", "s", "a-b", "a1", "1a", "Studio", "a_b", "a--b", "a-", &"a".repeat(32), &"a".repeat(33), ""] {
            assert_eq!(xenolib_log::network::is_host_id(id), is_host_id(id), "{id:?}");
        }
        for id in ["net_0123456789abcdef0123456789abcdef", "net_0123456789ABCDEF0123456789abcdef", "net_0123", "nett0123456789abcdef0123456789abcdef"] {
            assert_eq!(xenolib_log::network::is_network_id(id), is_network_id(id), "{id:?}");
        }
    }
}
