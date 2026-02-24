#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

mod errors;
mod events;
mod types;

#[cfg(test)]
mod test;

use errors::ContractError;
use types::{DataKey, PayoutRecord, SeverityLevel};

#[contract]
pub struct PayoutEngineContract;

#[contractimpl]
impl PayoutEngineContract {
    /// Initialize the payout engine
    pub fn initialize(
        env: Env,
        admin: Address,
        weather_policy_contract: Address,
        risk_pool_contract: Address,
    ) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::WeatherPolicyContract, &weather_policy_contract);
        env.storage()
            .instance()
            .set(&DataKey::RiskPoolContract, &risk_pool_contract);
        env.storage().instance().set(&DataKey::PayoutCount, &0_u64);
        env.storage()
            .instance()
            .set(&DataKey::TotalPaidOut, &0_i128);
        Ok(())
    }

    /// Process a payout for a triggered policy
    pub fn process_payout(
        env: Env,
        policy_id: u64,
        recipient: Address,
        coverage_amount: i128,
        severity_bps: u32,
    ) -> Result<u64, ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        if severity_bps > 10000 {
            return Err(ContractError::InvalidSeverity);
        }

        let multiplier = Self::calculate_multiplier(env.clone(), severity_bps)?;
        let payout_amount = coverage_amount * multiplier as i128 / 10000;

        let mut count: u64 = env
            .storage()
            .instance()
            .get(&DataKey::PayoutCount)
            .unwrap_or(0);
        count += 1;

        let severity = Self::classify_severity(severity_bps);

        let record = PayoutRecord {
            id: count,
            policy_id,
            recipient: recipient.clone(),
            amount: payout_amount,
            severity,
            severity_bps,
            timestamp: env.ledger().timestamp(),
            processed: true,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Payout(count), &record);
        env.storage()
            .persistent()
            .set(&DataKey::PayoutByPolicy(policy_id), &count);
        env.storage().instance().set(&DataKey::PayoutCount, &count);

        let mut total: i128 = env
            .storage()
            .instance()
            .get(&DataKey::TotalPaidOut)
            .unwrap_or(0);
        total += payout_amount;
        env.storage().instance().set(&DataKey::TotalPaidOut, &total);

        events::emit_payout_processed(&env, count, policy_id, &recipient, payout_amount);

        Ok(count)
    }

    /// Calculate the payout multiplier based on severity (graduated schedule)
    pub fn calculate_multiplier(_env: Env, severity_bps: u32) -> Result<u32, ContractError> {
        if severity_bps > 10000 {
            return Err(ContractError::InvalidSeverity);
        }

        let multiplier = if severity_bps <= 2500 {
            2500 // 25% payout for 0-25% severity
        } else if severity_bps <= 5000 {
            5000 // 50% payout for 25-50% severity
        } else if severity_bps <= 7500 {
            7500 // 75% payout for 50-75% severity
        } else {
            10000 // 100% payout for 75-100% severity
        };

        Ok(multiplier)
    }

    /// Process multiple payouts in a single transaction
    pub fn batch_process(
        env: Env,
        policy_ids: Vec<u64>,
        recipients: Vec<Address>,
        coverage_amounts: Vec<i128>,
        severity_bps_list: Vec<u32>,
    ) -> Result<u32, ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        let count = policy_ids.len();
        if count > 10 {
            return Err(ContractError::BatchTooLarge);
        }

        let mut processed = 0_u32;
        let mut total_amount = 0_i128;

        for i in 0..count {
            let policy_id = policy_ids.get(i).unwrap();
            let recipient = recipients.get(i).unwrap();
            let coverage = coverage_amounts.get(i).unwrap();
            let severity = severity_bps_list.get(i).unwrap();

            let payout_id =
                Self::process_payout(env.clone(), policy_id, recipient, coverage, severity)?;

            if let Some(record) = env
                .storage()
                .persistent()
                .get::<DataKey, PayoutRecord>(&DataKey::Payout(payout_id))
            {
                total_amount += record.amount;
            }
            processed += 1;
        }

        events::emit_batch_processed(&env, processed, total_amount);

        Ok(processed)
    }

    // --- Internal ---

    fn classify_severity(severity_bps: u32) -> SeverityLevel {
        if severity_bps <= 2500 {
            SeverityLevel::Low
        } else if severity_bps <= 5000 {
            SeverityLevel::Medium
        } else if severity_bps <= 7500 {
            SeverityLevel::High
        } else {
            SeverityLevel::Critical
        }
    }
}
