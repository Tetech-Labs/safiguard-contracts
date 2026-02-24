use soroban_sdk::{contracttype, Address};

#[contracttype]
#[derive(Clone, Debug)]
pub struct PoolShare {
    pub holder: Address,
    pub shares: i128,
    pub deposit_amount: i128,
    pub deposit_timestamp: u64,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PoolStats {
    pub total_deposits: i128,
    pub total_shares: i128,
    pub total_premiums_received: i128,
    pub total_payouts_released: i128,
    pub reserve_fund: i128,
    pub capital_adequacy_ratio: u32,
    pub share_holders_count: u32,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PoolConfig {
    pub min_deposit: i128,
    pub lockup_period: u64,
    pub reserve_ratio: u32,
    pub min_capital_adequacy: u32,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    TokenAddress,
    WeatherPolicyContract,
    PayoutEngineContract,
    PoolStats,
    PoolConfig,
    Share(Address),
    ShareHolders,
    TotalExposure,
}
