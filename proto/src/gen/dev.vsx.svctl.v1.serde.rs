// @generated
impl serde::Serialize for ClusterName {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let variant = match self {
            Self::Unspecified => "CLUSTER_NAME_UNSPECIFIED",
            Self::Devnet => "devnet",
            Self::Testnet => "testnet",
            Self::Mainnet => "mainnet",
        };
        serializer.serialize_str(variant)
    }
}
impl<'de> serde::Deserialize<'de> for ClusterName {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "CLUSTER_NAME_UNSPECIFIED",
            "devnet",
            "testnet",
            "mainnet",
        ];

        struct GeneratedVisitor;

        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = ClusterName;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "expected one of: {:?}", &FIELDS)
            }

            fn visit_i64<E>(self, v: i64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Signed(v), &self)
                    })
            }

            fn visit_u64<E>(self, v: u64) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                i32::try_from(v)
                    .ok()
                    .and_then(|x| x.try_into().ok())
                    .ok_or_else(|| {
                        serde::de::Error::invalid_value(serde::de::Unexpected::Unsigned(v), &self)
                    })
            }

            fn visit_str<E>(self, value: &str) -> std::result::Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                match value {
                    "CLUSTER_NAME_UNSPECIFIED" => Ok(ClusterName::Unspecified),
                    "devnet" => Ok(ClusterName::Devnet),
                    "testnet" => Ok(ClusterName::Testnet),
                    "mainnet" => Ok(ClusterName::Mainnet),
                    _ => Err(serde::de::Error::unknown_variant(value, FIELDS)),
                }
            }
        }
        deserializer.deserialize_any(GeneratedVisitor)
    }
}
impl serde::Serialize for Config {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.debug {
            len += 1;
        }
        if self.dry_run {
            len += 1;
        }
        if self.prompt {
            len += 1;
        }
        if !self.machines.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Config", len)?;
        if self.debug {
            struct_ser.serialize_field("debug", &self.debug)?;
        }
        if self.dry_run {
            struct_ser.serialize_field("dryRun", &self.dry_run)?;
        }
        if self.prompt {
            struct_ser.serialize_field("prompt", &self.prompt)?;
        }
        if !self.machines.is_empty() {
            struct_ser.serialize_field("machines", &self.machines)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Config {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "debug",
            "dry_run",
            "dryRun",
            "prompt",
            "machines",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Debug,
            DryRun,
            Prompt,
            Machines,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "debug" => Ok(GeneratedField::Debug),
                            "dryRun" | "dry_run" => Ok(GeneratedField::DryRun),
                            "prompt" => Ok(GeneratedField::Prompt),
                            "machines" => Ok(GeneratedField::Machines),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Config;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Config")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Config, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut debug__ = None;
                let mut dry_run__ = None;
                let mut prompt__ = None;
                let mut machines__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Debug => {
                            if debug__.is_some() {
                                return Err(serde::de::Error::duplicate_field("debug"));
                            }
                            debug__ = Some(map_.next_value()?);
                        }
                        GeneratedField::DryRun => {
                            if dry_run__.is_some() {
                                return Err(serde::de::Error::duplicate_field("dryRun"));
                            }
                            dry_run__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Prompt => {
                            if prompt__.is_some() {
                                return Err(serde::de::Error::duplicate_field("prompt"));
                            }
                            prompt__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Machines => {
                            if machines__.is_some() {
                                return Err(serde::de::Error::duplicate_field("machines"));
                            }
                            machines__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Config {
                    debug: debug__.unwrap_or_default(),
                    dry_run: dry_run__.unwrap_or_default(),
                    prompt: prompt__.unwrap_or_default(),
                    machines: machines__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Config", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Machine {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        if !self.ip_address.is_empty() {
            len += 1;
        }
        if !self.username.is_empty() {
            len += 1;
        }
        if !self.home_path.is_empty() {
            len += 1;
        }
        if !self.source_path.is_empty() {
            len += 1;
        }
        if !self.ledger_path.is_empty() {
            len += 1;
        }
        if !self.accounts_path.is_empty() {
            len += 1;
        }
        if !self.snapshot_path.is_empty() {
            len += 1;
        }
        if !self.validator_junk_pubkey.is_empty() {
            len += 1;
        }
        if !self.validator_identity_pubkey.is_empty() {
            len += 1;
        }
        if !self.vote_account_identity_pubkey.is_empty() {
            len += 1;
        }
        if !self.validator_withdrawer_pubkey.is_empty() {
            len += 1;
        }
        if !self.vote_account_withdrawer_pubkey.is_empty() {
            len += 1;
        }
        if self.watchtower.is_some() {
            len += 1;
        }
        if self.cluster != 0 {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Machine", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        if !self.ip_address.is_empty() {
            struct_ser.serialize_field("ipAddress", &self.ip_address)?;
        }
        if !self.username.is_empty() {
            struct_ser.serialize_field("username", &self.username)?;
        }
        if !self.home_path.is_empty() {
            struct_ser.serialize_field("homePath", &self.home_path)?;
        }
        if !self.source_path.is_empty() {
            struct_ser.serialize_field("sourcePath", &self.source_path)?;
        }
        if !self.ledger_path.is_empty() {
            struct_ser.serialize_field("ledgerPath", &self.ledger_path)?;
        }
        if !self.accounts_path.is_empty() {
            struct_ser.serialize_field("accountsPath", &self.accounts_path)?;
        }
        if !self.snapshot_path.is_empty() {
            struct_ser.serialize_field("snapshotPath", &self.snapshot_path)?;
        }
        if !self.validator_junk_pubkey.is_empty() {
            struct_ser.serialize_field("validatorJunkPubkey", &self.validator_junk_pubkey)?;
        }
        if !self.validator_identity_pubkey.is_empty() {
            struct_ser.serialize_field("validatorIdentityPubkey", &self.validator_identity_pubkey)?;
        }
        if !self.vote_account_identity_pubkey.is_empty() {
            struct_ser.serialize_field("voteAccountIdentityPubkey", &self.vote_account_identity_pubkey)?;
        }
        if !self.validator_withdrawer_pubkey.is_empty() {
            struct_ser.serialize_field("validatorWithdrawerPubkey", &self.validator_withdrawer_pubkey)?;
        }
        if !self.vote_account_withdrawer_pubkey.is_empty() {
            struct_ser.serialize_field("voteAccountWithdrawerPubkey", &self.vote_account_withdrawer_pubkey)?;
        }
        if let Some(v) = self.watchtower.as_ref() {
            struct_ser.serialize_field("watchtower", v)?;
        }
        if self.cluster != 0 {
            let v = ClusterName::try_from(self.cluster)
                .map_err(|_| serde::ser::Error::custom(format!("Invalid variant {}", self.cluster)))?;
            struct_ser.serialize_field("cluster", &v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Machine {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
            "ip_address",
            "ipAddress",
            "username",
            "home_path",
            "homePath",
            "source_path",
            "sourcePath",
            "ledger_path",
            "ledgerPath",
            "accounts_path",
            "accountsPath",
            "snapshot_path",
            "snapshotPath",
            "validator_junk_pubkey",
            "validatorJunkPubkey",
            "validator_identity_pubkey",
            "validatorIdentityPubkey",
            "vote_account_identity_pubkey",
            "voteAccountIdentityPubkey",
            "validator_withdrawer_pubkey",
            "validatorWithdrawerPubkey",
            "vote_account_withdrawer_pubkey",
            "voteAccountWithdrawerPubkey",
            "watchtower",
            "cluster",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
            IpAddress,
            Username,
            HomePath,
            SourcePath,
            LedgerPath,
            AccountsPath,
            SnapshotPath,
            ValidatorJunkPubkey,
            ValidatorIdentityPubkey,
            VoteAccountIdentityPubkey,
            ValidatorWithdrawerPubkey,
            VoteAccountWithdrawerPubkey,
            Watchtower,
            Cluster,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            "ipAddress" | "ip_address" => Ok(GeneratedField::IpAddress),
                            "username" => Ok(GeneratedField::Username),
                            "homePath" | "home_path" => Ok(GeneratedField::HomePath),
                            "sourcePath" | "source_path" => Ok(GeneratedField::SourcePath),
                            "ledgerPath" | "ledger_path" => Ok(GeneratedField::LedgerPath),
                            "accountsPath" | "accounts_path" => Ok(GeneratedField::AccountsPath),
                            "snapshotPath" | "snapshot_path" => Ok(GeneratedField::SnapshotPath),
                            "validatorJunkPubkey" | "validator_junk_pubkey" => Ok(GeneratedField::ValidatorJunkPubkey),
                            "validatorIdentityPubkey" | "validator_identity_pubkey" => Ok(GeneratedField::ValidatorIdentityPubkey),
                            "voteAccountIdentityPubkey" | "vote_account_identity_pubkey" => Ok(GeneratedField::VoteAccountIdentityPubkey),
                            "validatorWithdrawerPubkey" | "validator_withdrawer_pubkey" => Ok(GeneratedField::ValidatorWithdrawerPubkey),
                            "voteAccountWithdrawerPubkey" | "vote_account_withdrawer_pubkey" => Ok(GeneratedField::VoteAccountWithdrawerPubkey),
                            "watchtower" => Ok(GeneratedField::Watchtower),
                            "cluster" => Ok(GeneratedField::Cluster),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Machine;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Machine")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Machine, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                let mut ip_address__ = None;
                let mut username__ = None;
                let mut home_path__ = None;
                let mut source_path__ = None;
                let mut ledger_path__ = None;
                let mut accounts_path__ = None;
                let mut snapshot_path__ = None;
                let mut validator_junk_pubkey__ = None;
                let mut validator_identity_pubkey__ = None;
                let mut vote_account_identity_pubkey__ = None;
                let mut validator_withdrawer_pubkey__ = None;
                let mut vote_account_withdrawer_pubkey__ = None;
                let mut watchtower__ = None;
                let mut cluster__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                        GeneratedField::IpAddress => {
                            if ip_address__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ipAddress"));
                            }
                            ip_address__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Username => {
                            if username__.is_some() {
                                return Err(serde::de::Error::duplicate_field("username"));
                            }
                            username__ = Some(map_.next_value()?);
                        }
                        GeneratedField::HomePath => {
                            if home_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("homePath"));
                            }
                            home_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SourcePath => {
                            if source_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("sourcePath"));
                            }
                            source_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::LedgerPath => {
                            if ledger_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("ledgerPath"));
                            }
                            ledger_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::AccountsPath => {
                            if accounts_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("accountsPath"));
                            }
                            accounts_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::SnapshotPath => {
                            if snapshot_path__.is_some() {
                                return Err(serde::de::Error::duplicate_field("snapshotPath"));
                            }
                            snapshot_path__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ValidatorJunkPubkey => {
                            if validator_junk_pubkey__.is_some() {
                                return Err(serde::de::Error::duplicate_field("validatorJunkPubkey"));
                            }
                            validator_junk_pubkey__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ValidatorIdentityPubkey => {
                            if validator_identity_pubkey__.is_some() {
                                return Err(serde::de::Error::duplicate_field("validatorIdentityPubkey"));
                            }
                            validator_identity_pubkey__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VoteAccountIdentityPubkey => {
                            if vote_account_identity_pubkey__.is_some() {
                                return Err(serde::de::Error::duplicate_field("voteAccountIdentityPubkey"));
                            }
                            vote_account_identity_pubkey__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ValidatorWithdrawerPubkey => {
                            if validator_withdrawer_pubkey__.is_some() {
                                return Err(serde::de::Error::duplicate_field("validatorWithdrawerPubkey"));
                            }
                            validator_withdrawer_pubkey__ = Some(map_.next_value()?);
                        }
                        GeneratedField::VoteAccountWithdrawerPubkey => {
                            if vote_account_withdrawer_pubkey__.is_some() {
                                return Err(serde::de::Error::duplicate_field("voteAccountWithdrawerPubkey"));
                            }
                            vote_account_withdrawer_pubkey__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Watchtower => {
                            if watchtower__.is_some() {
                                return Err(serde::de::Error::duplicate_field("watchtower"));
                            }
                            watchtower__ = map_.next_value()?;
                        }
                        GeneratedField::Cluster => {
                            if cluster__.is_some() {
                                return Err(serde::de::Error::duplicate_field("cluster"));
                            }
                            cluster__ = Some(map_.next_value::<ClusterName>()? as i32);
                        }
                    }
                }
                Ok(Machine {
                    name: name__.unwrap_or_default(),
                    ip_address: ip_address__.unwrap_or_default(),
                    username: username__.unwrap_or_default(),
                    home_path: home_path__.unwrap_or_default(),
                    source_path: source_path__.unwrap_or_default(),
                    ledger_path: ledger_path__.unwrap_or_default(),
                    accounts_path: accounts_path__.unwrap_or_default(),
                    snapshot_path: snapshot_path__.unwrap_or_default(),
                    validator_junk_pubkey: validator_junk_pubkey__.unwrap_or_default(),
                    validator_identity_pubkey: validator_identity_pubkey__.unwrap_or_default(),
                    vote_account_identity_pubkey: vote_account_identity_pubkey__.unwrap_or_default(),
                    validator_withdrawer_pubkey: validator_withdrawer_pubkey__.unwrap_or_default(),
                    vote_account_withdrawer_pubkey: vote_account_withdrawer_pubkey__.unwrap_or_default(),
                    watchtower: watchtower__,
                    cluster: cluster__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Machine", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for UserConfig {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.name.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.UserConfig", len)?;
        if !self.name.is_empty() {
            struct_ser.serialize_field("name", &self.name)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for UserConfig {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "name",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Name,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "name" => Ok(GeneratedField::Name),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = UserConfig;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.UserConfig")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<UserConfig, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut name__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Name => {
                            if name__.is_some() {
                                return Err(serde::de::Error::duplicate_field("name"));
                            }
                            name__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(UserConfig {
                    name: name__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.UserConfig", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Validator {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.identity.is_empty() {
            len += 1;
        }
        if !self.withdrawer.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Validator", len)?;
        if !self.identity.is_empty() {
            struct_ser.serialize_field("identity", &self.identity)?;
        }
        if !self.withdrawer.is_empty() {
            struct_ser.serialize_field("withdrawer", &self.withdrawer)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Validator {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "identity",
            "withdrawer",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Identity,
            Withdrawer,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "identity" => Ok(GeneratedField::Identity),
                            "withdrawer" => Ok(GeneratedField::Withdrawer),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Validator;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Validator")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Validator, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut identity__ = None;
                let mut withdrawer__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Identity => {
                            if identity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("identity"));
                            }
                            identity__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Withdrawer => {
                            if withdrawer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("withdrawer"));
                            }
                            withdrawer__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(Validator {
                    identity: identity__.unwrap_or_default(),
                    withdrawer: withdrawer__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Validator", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for VoteAccount {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.identity.is_empty() {
            len += 1;
        }
        if !self.withdrawer.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.VoteAccount", len)?;
        if !self.identity.is_empty() {
            struct_ser.serialize_field("identity", &self.identity)?;
        }
        if !self.withdrawer.is_empty() {
            struct_ser.serialize_field("withdrawer", &self.withdrawer)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for VoteAccount {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "identity",
            "withdrawer",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Identity,
            Withdrawer,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "identity" => Ok(GeneratedField::Identity),
                            "withdrawer" => Ok(GeneratedField::Withdrawer),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = VoteAccount;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.VoteAccount")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<VoteAccount, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut identity__ = None;
                let mut withdrawer__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Identity => {
                            if identity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("identity"));
                            }
                            identity__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Withdrawer => {
                            if withdrawer__.is_some() {
                                return Err(serde::de::Error::duplicate_field("withdrawer"));
                            }
                            withdrawer__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(VoteAccount {
                    identity: identity__.unwrap_or_default(),
                    withdrawer: withdrawer__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.VoteAccount", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for Watchtower {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if self.monitor_active_stake {
            len += 1;
        }
        if self.minimum_validator_identity_balance != 0 {
            len += 1;
        }
        if self.interval != 0 {
            len += 1;
        }
        if !self.validator_identity.is_empty() {
            len += 1;
        }
        if self.telegram.is_some() {
            len += 1;
        }
        if self.twilio.is_some() {
            len += 1;
        }
        if self.pagerduty.is_some() {
            len += 1;
        }
        if self.slack.is_some() {
            len += 1;
        }
        if self.discord.is_some() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Watchtower", len)?;
        if self.monitor_active_stake {
            struct_ser.serialize_field("monitorActiveStake", &self.monitor_active_stake)?;
        }
        if self.minimum_validator_identity_balance != 0 {
            struct_ser.serialize_field("minimumValidatorIdentityBalance", &self.minimum_validator_identity_balance)?;
        }
        if self.interval != 0 {
            struct_ser.serialize_field("interval", &self.interval)?;
        }
        if !self.validator_identity.is_empty() {
            struct_ser.serialize_field("validatorIdentity", &self.validator_identity)?;
        }
        if let Some(v) = self.telegram.as_ref() {
            struct_ser.serialize_field("telegram", v)?;
        }
        if let Some(v) = self.twilio.as_ref() {
            struct_ser.serialize_field("twilio", v)?;
        }
        if let Some(v) = self.pagerduty.as_ref() {
            struct_ser.serialize_field("pagerduty", v)?;
        }
        if let Some(v) = self.slack.as_ref() {
            struct_ser.serialize_field("slack", v)?;
        }
        if let Some(v) = self.discord.as_ref() {
            struct_ser.serialize_field("discord", v)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for Watchtower {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "monitor_active_stake",
            "monitorActiveStake",
            "minimum_validator_identity_balance",
            "minimumValidatorIdentityBalance",
            "interval",
            "validator_identity",
            "validatorIdentity",
            "telegram",
            "twilio",
            "pagerduty",
            "slack",
            "discord",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            MonitorActiveStake,
            MinimumValidatorIdentityBalance,
            Interval,
            ValidatorIdentity,
            Telegram,
            Twilio,
            Pagerduty,
            Slack,
            Discord,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "monitorActiveStake" | "monitor_active_stake" => Ok(GeneratedField::MonitorActiveStake),
                            "minimumValidatorIdentityBalance" | "minimum_validator_identity_balance" => Ok(GeneratedField::MinimumValidatorIdentityBalance),
                            "interval" => Ok(GeneratedField::Interval),
                            "validatorIdentity" | "validator_identity" => Ok(GeneratedField::ValidatorIdentity),
                            "telegram" => Ok(GeneratedField::Telegram),
                            "twilio" => Ok(GeneratedField::Twilio),
                            "pagerduty" => Ok(GeneratedField::Pagerduty),
                            "slack" => Ok(GeneratedField::Slack),
                            "discord" => Ok(GeneratedField::Discord),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = Watchtower;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Watchtower")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<Watchtower, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut monitor_active_stake__ = None;
                let mut minimum_validator_identity_balance__ = None;
                let mut interval__ = None;
                let mut validator_identity__ = None;
                let mut telegram__ = None;
                let mut twilio__ = None;
                let mut pagerduty__ = None;
                let mut slack__ = None;
                let mut discord__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::MonitorActiveStake => {
                            if monitor_active_stake__.is_some() {
                                return Err(serde::de::Error::duplicate_field("monitorActiveStake"));
                            }
                            monitor_active_stake__ = Some(map_.next_value()?);
                        }
                        GeneratedField::MinimumValidatorIdentityBalance => {
                            if minimum_validator_identity_balance__.is_some() {
                                return Err(serde::de::Error::duplicate_field("minimumValidatorIdentityBalance"));
                            }
                            minimum_validator_identity_balance__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::Interval => {
                            if interval__.is_some() {
                                return Err(serde::de::Error::duplicate_field("interval"));
                            }
                            interval__ = 
                                Some(map_.next_value::<::pbjson::private::NumberDeserialize<_>>()?.0)
                            ;
                        }
                        GeneratedField::ValidatorIdentity => {
                            if validator_identity__.is_some() {
                                return Err(serde::de::Error::duplicate_field("validatorIdentity"));
                            }
                            validator_identity__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Telegram => {
                            if telegram__.is_some() {
                                return Err(serde::de::Error::duplicate_field("telegram"));
                            }
                            telegram__ = map_.next_value()?;
                        }
                        GeneratedField::Twilio => {
                            if twilio__.is_some() {
                                return Err(serde::de::Error::duplicate_field("twilio"));
                            }
                            twilio__ = map_.next_value()?;
                        }
                        GeneratedField::Pagerduty => {
                            if pagerduty__.is_some() {
                                return Err(serde::de::Error::duplicate_field("pagerduty"));
                            }
                            pagerduty__ = map_.next_value()?;
                        }
                        GeneratedField::Slack => {
                            if slack__.is_some() {
                                return Err(serde::de::Error::duplicate_field("slack"));
                            }
                            slack__ = map_.next_value()?;
                        }
                        GeneratedField::Discord => {
                            if discord__.is_some() {
                                return Err(serde::de::Error::duplicate_field("discord"));
                            }
                            discord__ = map_.next_value()?;
                        }
                    }
                }
                Ok(Watchtower {
                    monitor_active_stake: monitor_active_stake__.unwrap_or_default(),
                    minimum_validator_identity_balance: minimum_validator_identity_balance__.unwrap_or_default(),
                    interval: interval__.unwrap_or_default(),
                    validator_identity: validator_identity__.unwrap_or_default(),
                    telegram: telegram__,
                    twilio: twilio__,
                    pagerduty: pagerduty__,
                    slack: slack__,
                    discord: discord__,
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Watchtower", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for watchtower::Discord {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.webhook.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Watchtower.Discord", len)?;
        if !self.webhook.is_empty() {
            struct_ser.serialize_field("webhook", &self.webhook)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for watchtower::Discord {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "webhook",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Webhook,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "webhook" => Ok(GeneratedField::Webhook),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = watchtower::Discord;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Watchtower.Discord")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<watchtower::Discord, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut webhook__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Webhook => {
                            if webhook__.is_some() {
                                return Err(serde::de::Error::duplicate_field("webhook"));
                            }
                            webhook__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(watchtower::Discord {
                    webhook: webhook__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Watchtower.Discord", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for watchtower::PagerDuty {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.integration_key.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Watchtower.PagerDuty", len)?;
        if !self.integration_key.is_empty() {
            struct_ser.serialize_field("integrationKey", &self.integration_key)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for watchtower::PagerDuty {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "integration_key",
            "integrationKey",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            IntegrationKey,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "integrationKey" | "integration_key" => Ok(GeneratedField::IntegrationKey),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = watchtower::PagerDuty;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Watchtower.PagerDuty")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<watchtower::PagerDuty, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut integration_key__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::IntegrationKey => {
                            if integration_key__.is_some() {
                                return Err(serde::de::Error::duplicate_field("integrationKey"));
                            }
                            integration_key__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(watchtower::PagerDuty {
                    integration_key: integration_key__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Watchtower.PagerDuty", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for watchtower::Slack {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.webhook.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Watchtower.Slack", len)?;
        if !self.webhook.is_empty() {
            struct_ser.serialize_field("webhook", &self.webhook)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for watchtower::Slack {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "webhook",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Webhook,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "webhook" => Ok(GeneratedField::Webhook),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = watchtower::Slack;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Watchtower.Slack")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<watchtower::Slack, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut webhook__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Webhook => {
                            if webhook__.is_some() {
                                return Err(serde::de::Error::duplicate_field("webhook"));
                            }
                            webhook__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(watchtower::Slack {
                    webhook: webhook__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Watchtower.Slack", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for watchtower::Telegram {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.bot_token.is_empty() {
            len += 1;
        }
        if !self.chat_id.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Watchtower.Telegram", len)?;
        if !self.bot_token.is_empty() {
            struct_ser.serialize_field("botToken", &self.bot_token)?;
        }
        if !self.chat_id.is_empty() {
            struct_ser.serialize_field("chatId", &self.chat_id)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for watchtower::Telegram {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "bot_token",
            "botToken",
            "chat_id",
            "chatId",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            BotToken,
            ChatId,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "botToken" | "bot_token" => Ok(GeneratedField::BotToken),
                            "chatId" | "chat_id" => Ok(GeneratedField::ChatId),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = watchtower::Telegram;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Watchtower.Telegram")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<watchtower::Telegram, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut bot_token__ = None;
                let mut chat_id__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::BotToken => {
                            if bot_token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("botToken"));
                            }
                            bot_token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::ChatId => {
                            if chat_id__.is_some() {
                                return Err(serde::de::Error::duplicate_field("chatId"));
                            }
                            chat_id__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(watchtower::Telegram {
                    bot_token: bot_token__.unwrap_or_default(),
                    chat_id: chat_id__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Watchtower.Telegram", FIELDS, GeneratedVisitor)
    }
}
impl serde::Serialize for watchtower::Twilio {
    #[allow(deprecated)]
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        use serde::ser::SerializeStruct;
        let mut len = 0;
        if !self.account.is_empty() {
            len += 1;
        }
        if !self.token.is_empty() {
            len += 1;
        }
        if !self.to.is_empty() {
            len += 1;
        }
        if !self.from.is_empty() {
            len += 1;
        }
        let mut struct_ser = serializer.serialize_struct("dev.vsx.svctl.v1.Watchtower.Twilio", len)?;
        if !self.account.is_empty() {
            struct_ser.serialize_field("account", &self.account)?;
        }
        if !self.token.is_empty() {
            struct_ser.serialize_field("token", &self.token)?;
        }
        if !self.to.is_empty() {
            struct_ser.serialize_field("to", &self.to)?;
        }
        if !self.from.is_empty() {
            struct_ser.serialize_field("from", &self.from)?;
        }
        struct_ser.end()
    }
}
impl<'de> serde::Deserialize<'de> for watchtower::Twilio {
    #[allow(deprecated)]
    fn deserialize<D>(deserializer: D) -> std::result::Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        const FIELDS: &[&str] = &[
            "account",
            "token",
            "to",
            "from",
        ];

        #[allow(clippy::enum_variant_names)]
        enum GeneratedField {
            Account,
            Token,
            To,
            From,
        }
        impl<'de> serde::Deserialize<'de> for GeneratedField {
            fn deserialize<D>(deserializer: D) -> std::result::Result<GeneratedField, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                struct GeneratedVisitor;

                impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
                    type Value = GeneratedField;

                    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        write!(formatter, "expected one of: {:?}", &FIELDS)
                    }

                    #[allow(unused_variables)]
                    fn visit_str<E>(self, value: &str) -> std::result::Result<GeneratedField, E>
                    where
                        E: serde::de::Error,
                    {
                        match value {
                            "account" => Ok(GeneratedField::Account),
                            "token" => Ok(GeneratedField::Token),
                            "to" => Ok(GeneratedField::To),
                            "from" => Ok(GeneratedField::From),
                            _ => Err(serde::de::Error::unknown_field(value, FIELDS)),
                        }
                    }
                }
                deserializer.deserialize_identifier(GeneratedVisitor)
            }
        }
        struct GeneratedVisitor;
        impl<'de> serde::de::Visitor<'de> for GeneratedVisitor {
            type Value = watchtower::Twilio;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("struct dev.vsx.svctl.v1.Watchtower.Twilio")
            }

            fn visit_map<V>(self, mut map_: V) -> std::result::Result<watchtower::Twilio, V::Error>
                where
                    V: serde::de::MapAccess<'de>,
            {
                let mut account__ = None;
                let mut token__ = None;
                let mut to__ = None;
                let mut from__ = None;
                while let Some(k) = map_.next_key()? {
                    match k {
                        GeneratedField::Account => {
                            if account__.is_some() {
                                return Err(serde::de::Error::duplicate_field("account"));
                            }
                            account__ = Some(map_.next_value()?);
                        }
                        GeneratedField::Token => {
                            if token__.is_some() {
                                return Err(serde::de::Error::duplicate_field("token"));
                            }
                            token__ = Some(map_.next_value()?);
                        }
                        GeneratedField::To => {
                            if to__.is_some() {
                                return Err(serde::de::Error::duplicate_field("to"));
                            }
                            to__ = Some(map_.next_value()?);
                        }
                        GeneratedField::From => {
                            if from__.is_some() {
                                return Err(serde::de::Error::duplicate_field("from"));
                            }
                            from__ = Some(map_.next_value()?);
                        }
                    }
                }
                Ok(watchtower::Twilio {
                    account: account__.unwrap_or_default(),
                    token: token__.unwrap_or_default(),
                    to: to__.unwrap_or_default(),
                    from: from__.unwrap_or_default(),
                })
            }
        }
        deserializer.deserialize_struct("dev.vsx.svctl.v1.Watchtower.Twilio", FIELDS, GeneratedVisitor)
    }
}
