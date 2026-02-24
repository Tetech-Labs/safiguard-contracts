use soroban_sdk::{contracttype, Address, String};

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum PolicyStatus {
    Active,
    Triggered,
    PaidOut,
    Expired,
    Cancelled,
}

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum CoverageType {
    Drought,
    Flood,
    Frost,
    ExcessiveRain,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Region {
    pub id: u32,
    pub name: String,
    pub latitude: i64,
    pub longitude: i64,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct Policy {
    pub id: u64,
    pub holder: Address,
    pub region_id: u32,
    pub coverage_type: CoverageType,
    pub coverage_amount: i128,
    pub premium_paid: i128,
    pub start_timestamp: u64,
    pub end_timestamp: u64,
    pub status: PolicyStatus,
    pub payout_amount: i128,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PremiumParams {
    pub base_rate: u32,
    pub risk_multiplier: u32,
    pub season_factor: u32,
    pub loading_factor: u32,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    PolicyCount,
    Policy(u64),
    PolicyByHolder(Address),
    OracleContract,
    RiskPoolContract,
    PayoutEngineContract,
    PremiumParams,
    Region(u32),
    RegionCount,
}
