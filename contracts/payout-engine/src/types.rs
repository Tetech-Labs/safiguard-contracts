use soroban_sdk::{contracttype, Address};

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum SeverityLevel {
    Low,      // 0-25% -> 25% payout
    Medium,   // 25-50% -> 50% payout
    High,     // 50-75% -> 75% payout
    Critical, // 75-100% -> 100% payout
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct PayoutRecord {
    pub id: u64,
    pub policy_id: u64,
    pub recipient: Address,
    pub amount: i128,
    pub severity: SeverityLevel,
    pub severity_bps: u32,
    pub timestamp: u64,
    pub processed: bool,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    WeatherPolicyContract,
    RiskPoolContract,
    PayoutCount,
    Payout(u64),
    PayoutByPolicy(u64),
    TotalPaidOut,
}
