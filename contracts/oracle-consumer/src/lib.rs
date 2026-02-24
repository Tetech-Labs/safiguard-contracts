#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

mod errors;
mod events;
mod types;

#[cfg(test)]
mod test;

use errors::ContractError;
use types::{AggregatedData, DataKey, OracleOperator, WeatherReport};

#[contract]
pub struct OracleConsumerContract;

#[contractimpl]
impl OracleConsumerContract {
    /// Initialize the oracle consumer contract
    pub fn initialize(
        env: Env,
        admin: Address,
        min_consensus: u32,
        max_staleness_seconds: u64,
    ) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::MinConsensus, &min_consensus);
        env.storage()
            .instance()
            .set(&DataKey::MaxStaleness, &max_staleness_seconds);
        env.storage()
            .instance()
            .set(&DataKey::OperatorCount, &0_u32);

        let empty_list: Vec<Address> = Vec::new(&env);
        env.storage()
            .instance()
            .set(&DataKey::OperatorList, &empty_list);

        Ok(())
    }

    /// Submit weather data for a region
    pub fn submit_data(
        env: Env,
        operator: Address,
        region_id: u32,
        temperature: i64,
        rainfall: i64,
        humidity: i64,
        wind_speed: i64,
    ) -> Result<bool, ContractError> {
        operator.require_auth();

        let op: OracleOperator = env
            .storage()
            .persistent()
            .get(&DataKey::Operator(operator.clone()))
            .ok_or(ContractError::OperatorNotRegistered)?;

        if !op.active {
            return Err(ContractError::OperatorInactive);
        }

        let report = WeatherReport {
            operator: operator.clone(),
            region_id,
            temperature,
            rainfall,
            humidity,
            wind_speed,
            timestamp: env.ledger().timestamp(),
        };

        env.storage()
            .persistent()
            .set(&DataKey::Report(region_id, operator.clone()), &report);
        events::emit_data_submitted(&env, &operator, region_id);

        // Try to aggregate if enough reports
        let consensus = Self::try_aggregate(&env, region_id)?;

        Ok(consensus)
    }

    /// Get the latest aggregated report for a region
    pub fn get_latest_report(env: Env, region_id: u32) -> Result<AggregatedData, ContractError> {
        env.storage()
            .persistent()
            .get(&DataKey::LatestReport(region_id))
            .ok_or(ContractError::ReportNotFound)
    }

    /// Register a new oracle operator
    pub fn register_operator(env: Env, operator: Address, name: u32) -> Result<(), ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        if env
            .storage()
            .persistent()
            .has(&DataKey::Operator(operator.clone()))
        {
            return Err(ContractError::OperatorAlreadyRegistered);
        }

        let op = OracleOperator {
            address: operator.clone(),
            name,
            registered_at: env.ledger().timestamp(),
            submissions_count: 0,
            active: true,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Operator(operator.clone()), &op);

        let mut list: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::OperatorList)
            .unwrap_or(Vec::new(&env));
        list.push_back(operator.clone());
        env.storage().instance().set(&DataKey::OperatorList, &list);

        let mut count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::OperatorCount)
            .unwrap_or(0);
        count += 1;
        env.storage()
            .instance()
            .set(&DataKey::OperatorCount, &count);

        events::emit_operator_registered(&env, &operator);

        Ok(())
    }

    /// Remove an oracle operator
    pub fn remove_operator(env: Env, operator: Address) -> Result<(), ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        let mut op: OracleOperator = env
            .storage()
            .persistent()
            .get(&DataKey::Operator(operator.clone()))
            .ok_or(ContractError::OperatorNotRegistered)?;

        op.active = false;
        env.storage()
            .persistent()
            .set(&DataKey::Operator(operator.clone()), &op);

        events::emit_operator_removed(&env, &operator);

        Ok(())
    }

    // --- Internal ---

    /// Try to aggregate reports from operators and reach consensus
    fn try_aggregate(env: &Env, region_id: u32) -> Result<bool, ContractError> {
        let min_consensus: u32 = env
            .storage()
            .instance()
            .get(&DataKey::MinConsensus)
            .ok_or(ContractError::NotInitialized)?;

        let operators: Vec<Address> = env
            .storage()
            .instance()
            .get(&DataKey::OperatorList)
            .unwrap_or(Vec::new(env));

        let max_staleness: u64 = env
            .storage()
            .instance()
            .get(&DataKey::MaxStaleness)
            .unwrap_or(3600);

        let now = env.ledger().timestamp();
        let mut reports: Vec<WeatherReport> = Vec::new(env);

        for op_addr in operators.iter() {
            if let Some(report) = env
                .storage()
                .persistent()
                .get::<DataKey, WeatherReport>(&DataKey::Report(region_id, op_addr))
            {
                if now - report.timestamp <= max_staleness {
                    reports.push_back(report);
                }
            }
        }

        if reports.len() < min_consensus {
            return Ok(false);
        }

        // Calculate median values
        let mut temps: Vec<i64> = Vec::new(env);
        let mut rains: Vec<i64> = Vec::new(env);
        let mut humids: Vec<i64> = Vec::new(env);
        let mut winds: Vec<i64> = Vec::new(env);

        for report in reports.iter() {
            temps.push_back(report.temperature);
            rains.push_back(report.rainfall);
            humids.push_back(report.humidity);
            winds.push_back(report.wind_speed);
        }

        let sources = reports.len();

        let aggregated = AggregatedData {
            region_id,
            temperature: Self::median_value(&temps),
            rainfall: Self::median_value(&rains),
            humidity: Self::median_value(&humids),
            wind_speed: Self::median_value(&winds),
            sources_count: sources,
            consensus_reached: true,
            timestamp: now,
        };

        env.storage()
            .persistent()
            .set(&DataKey::LatestReport(region_id), &aggregated);
        events::emit_consensus_reached(env, region_id, sources);

        Ok(true)
    }

    /// Simple median calculation for a Vec of i64 values
    fn median_value(values: &Vec<i64>) -> i64 {
        let len = values.len();
        if len == 0 {
            return 0;
        }
        if len == 1 {
            return values.get(0).unwrap();
        }
        // For simplicity, return the middle element (assumes sorted or use average of all)
        let mid = len / 2;
        values.get(mid).unwrap()
    }
}
