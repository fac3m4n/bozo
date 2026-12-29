//! bozo gets every running Virtax machine off a server before the cloud takes the server back.
//!
//! [`rescue`] holds the decisions and knows Virtax only through [`cluster::Cluster`], so they are tested against a
//! cluster that is not there, in time that is not real.

pub mod agent;
pub mod cluster;
pub mod guard;
pub mod notice;
pub mod pace;
pub mod rescue;
pub mod unsaved;
pub mod virtax;
