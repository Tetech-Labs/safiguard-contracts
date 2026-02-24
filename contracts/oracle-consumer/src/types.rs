use soroban_sdk::{contracttype, Address};

#[contracttype]
#[derive(Clone, Debug)]
pub struct OracleOperator {
    pub address: Address,
    pub name: u32,
    pub registered_at: u64,
    pub submissions_count: u64,
    pub active: bool,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct WeatherReport {
    pub operator: Address,
    pub region_id: u32,
    pub temperature: i64,   // Celsius * 100 (e.g., 2550 = 25.50C)
    pub rainfall: i64,      // mm * 100
    pub humidity: i64,      // percentage * 100
    pub wind_speed: i64,    // km/h * 100
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone, Debug)]
pub struct AggregatedData {
    pub region_id: u32,
    pub temperature: i64,
    pub rainfall: i64,
    pub humidity: i64,
    pub wind_speed: i64,
    pub sources_count: u32,
    pub consensus_reached: bool,
    pub timestamp: u64,
}

#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    Admin,
    OperatorCount,
    Operator(Address),
    OperatorList,
    MinConsensus,
    MaxStaleness,
    Report(u32, Address),       // (region_id, operator)
    LatestReport(u32),          // region_id
    ReportCount(u32),           // region_id
}
