//! rustrtc 0.6 uses the original IPv4 IGD API. Use the async-only implementation
//! from igd-next so the optional service never pulls in a synchronous HTTP stack.
pub use igd_next::{AddPortError, PortMappingProtocol};

pub mod aio {
    use super::*;
    use igd_next::{RemovePortError, SearchError, SearchOptions, aio::tokio};
    use std::net::{IpAddr, Ipv4Addr, SocketAddrV4};

    #[derive(Clone, Debug)]
    pub struct Gateway(igd_next::aio::Gateway<tokio::Tokio>);

    pub async fn search_gateway(options: SearchOptions) -> Result<Gateway, SearchError> {
        tokio::search_gateway(options).await.map(Gateway)
    }

    impl Gateway {
        pub async fn get_external_ip(&self) -> std::io::Result<Ipv4Addr> {
            match self
                .0
                .get_external_ip()
                .await
                .map_err(std::io::Error::other)?
            {
                IpAddr::V4(ip) => Ok(ip),
                IpAddr::V6(_) => Err(std::io::ErrorKind::Unsupported.into()),
            }
        }

        pub async fn add_port(
            &self,
            protocol: PortMappingProtocol,
            port: u16,
            local: SocketAddrV4,
            lease: u32,
            label: &str,
        ) -> Result<(), AddPortError> {
            self.0
                .add_port(protocol, port, local.into(), lease, label)
                .await
        }

        pub async fn remove_port(
            &self,
            protocol: PortMappingProtocol,
            port: u16,
        ) -> Result<(), RemovePortError> {
            self.0.remove_port(protocol, port).await
        }
    }
}
