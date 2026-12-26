use arkecosystem_crypto::enums::Network;
use arkecosystem_crypto::utils::core::address::SthAddress;

use crate::traits::address::AddressUnit;

pub struct STH {
    path: String,
}

impl AddressUnit for STH {
    type Address = SthAddress;

    fn new(addr: impl Into<String>) -> Self {
        Self {
            path: addr.into(),
        }
    }

    fn validate(&self) -> anyhow::Result<bool> {
        let is_valid = SthAddress::validate(
            &self.path,
            Network::Mainnet.version()
        );

        match is_valid {
            Ok(_) => Ok(true),
            Err(e) => {
                log::debug!("address validation {e}");
                Ok(false)
            }
        }
    }

    fn get(&self) -> &str {
        &self.path
    }

    fn get_as_type(&self) -> anyhow::Result<Self::Address> {
        let addr: SthAddress = self.path.parse()?;

        Ok(addr)
    }
}
