#[cfg(feature = "unifi")]
pub mod access_point;
#[cfg(feature = "unifi")]
pub mod client;
pub mod common;
#[cfg(feature = "unifi")]
pub mod device;
#[cfg(feature = "unifi")]
pub mod device_details;
#[cfg(feature = "unifi")]
pub mod device_statistics;
#[cfg(feature = "unifi")]
pub mod firewall;
#[cfg(feature = "unifi")]
pub mod guest;
#[cfg(feature = "unifi")]
pub mod site;
#[cfg(feature = "unifi")]
pub mod site_device;
#[cfg(feature = "unifi")]
pub mod switching;
#[cfg(feature = "unifi")]
pub mod voucher;
#[cfg(feature = "unifi")]
pub mod wifi;

#[cfg(feature = "unifi")]
pub use access_point::APModel;
#[cfg(feature = "unifi")]
pub use client::{
    AccessType, Client, ClientAccess, ClientConnection, ClientType, ConnectionAccess,
    ConnectionType,
};
pub use common::{EntityMetadata, IpAddress, MacAddress, Origin, Timestamp};
#[cfg(feature = "unifi")]
pub use device::{Device, DeviceType};
#[cfg(feature = "unifi")]
pub use device_details::{
    AccessPointFeature, DeviceDetails, DeviceFeatures, DeviceUplink, InterfaceState, LocalLag,
    PhysicalInterfaces, PoE, Port, PortConnector, Radio, SwitchingFeature, TxPowerMode,
    WirelessStandard,
};
#[cfg(feature = "unifi")]
pub use device_statistics::{
    DeviceStatistics, RadioStatistics, StatisticsInterfaces, StatisticsUplink,
};
#[cfg(feature = "unifi")]
pub use firewall::{FirewallAction, FirewallPolicy, FirewallZone};
#[cfg(feature = "unifi")]
pub use guest::{HotspotGuest, HotspotGuestDetails, PersonalWifiPassword};
#[cfg(feature = "unifi")]
pub use site::Site;
#[cfg(feature = "unifi")]
pub use site_device::{DeviceFeature, DeviceInterface, DeviceState, SiteDevice};
#[cfg(feature = "unifi")]
pub use switching::{
    Lag, LagKind, LagMember, McLag, McLagDomain, McLagPeer, McLagPeerRole, SwitchStack,
    SwitchStackLag, SwitchStackLagMember, SwitchStackUnit, SwitchStackUnitRole,
};
#[cfg(feature = "unifi")]
pub use voucher::Voucher;
#[cfg(feature = "unifi")]
pub use wifi::{
    BroadcastingDeviceFilter, MacAddressFormat, NasIdSource, OpenEncryption, PmfMode,
    RadiusMacAuthentication, RadiusNasId, SaeConfiguration, StandardWifiSettings,
    WifiBasicDataRates, WifiBlackoutDay, WifiBlackoutSchedule, WifiBroadcast, WifiBroadcastDetails,
    WifiBroadcastKind, WifiBroadcastType, WifiClientFilteringPolicy, WifiDnsAssistance,
    WifiDtimPeriods, WifiFrequency, WifiHandoffSuggestions, WifiHotspotConfiguration,
    WifiMdnsPolicy, WifiMdnsProxyConfiguration, WifiMdnsService, WifiMdnsServiceName,
    WifiMulticastFilteringPolicy, WifiNetworkReference, WifiNonEnterpriseRadiusConfiguration,
    WifiPresharedKey, WifiRadiusConfiguration, WifiSecurity, WifiSecurityConfiguration,
    WifiSecurityOverview, WifiTimeRange, WifiWeekday, Wpa3EnterpriseMode,
};
