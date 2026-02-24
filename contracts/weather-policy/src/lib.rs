#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Env, Vec};

mod errors;
mod events;
mod types;

#[cfg(test)]
mod test;

use errors::ContractError;
use types::{CoverageType, DataKey, Policy, PolicyStatus, PremiumParams};

#[contract]
pub struct WeatherPolicyContract;

#[contractimpl]
impl WeatherPolicyContract {
    /// Initialize the contract with admin and dependent contract addresses
    pub fn initialize(
        env: Env,
        admin: Address,
        oracle_contract: Address,
        risk_pool_contract: Address,
        payout_engine_contract: Address,
    ) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::OracleContract, &oracle_contract);
        env.storage()
            .instance()
            .set(&DataKey::RiskPoolContract, &risk_pool_contract);
        env.storage()
            .instance()
            .set(&DataKey::PayoutEngineContract, &payout_engine_contract);
        env.storage().instance().set(&DataKey::PolicyCount, &0_u64);

        let default_params = PremiumParams {
            base_rate: 500,       // 5.00%
            risk_multiplier: 100, // 1.00x
            season_factor: 100,   // 1.00x
            loading_factor: 105,  // 1.05x (5% loading)
        };
        env.storage()
            .instance()
            .set(&DataKey::PremiumParams, &default_params);
        Ok(())
    }

    /// Purchase a new insurance policy
    pub fn purchase_policy(
        env: Env,
        holder: Address,
        region_id: u32,
        coverage_type: CoverageType,
        coverage_amount: i128,
        duration_days: u32,
    ) -> Result<u64, ContractError> {
        holder.require_auth();

        if coverage_amount <= 0 {
            return Err(ContractError::InvalidCoverageAmount);
        }
        if duration_days == 0 || duration_days > 365 {
            return Err(ContractError::InvalidDuration);
        }

        let premium = Self::calculate_premium(
            env.clone(),
            coverage_amount,
            region_id,
            coverage_type.clone() as u32,
        )?;

        let mut count: u64 = env
            .storage()
            .instance()
            .get(&DataKey::PolicyCount)
            .unwrap_or(0);
        count += 1;

        let now = env.ledger().timestamp();
        let policy = Policy {
            id: count,
            holder: holder.clone(),
            region_id,
            coverage_type,
            coverage_amount,
            premium_paid: premium,
            start_timestamp: now,
            end_timestamp: now + (duration_days as u64 * 86400),
            status: PolicyStatus::Active,
            payout_amount: 0,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Policy(count), &policy);
        env.storage().instance().set(&DataKey::PolicyCount, &count);

        events::emit_policy_created(&env, count, &holder, coverage_amount);

        Ok(count)
    }

    /// Calculate the premium for a given coverage amount
    /// Formula: Premium = Coverage * BaseRate * RiskMultiplier * SeasonFactor * LoadingFactor
    pub fn calculate_premium(
        env: Env,
        coverage_amount: i128,
        _region_id: u32,
        _coverage_type: u32,
    ) -> Result<i128, ContractError> {
        let params: PremiumParams = env
            .storage()
            .instance()
            .get(&DataKey::PremiumParams)
            .ok_or(ContractError::NotInitialized)?;

        // Premium = Coverage * (base_rate/10000) * (risk_multiplier/100) * (season_factor/100) * (loading_factor/100)
        let premium = coverage_amount
            * params.base_rate as i128
            * params.risk_multiplier as i128
            * params.season_factor as i128
            * params.loading_factor as i128
            / (10000 * 100 * 100 * 100);

        Ok(premium)
    }

    /// Trigger a payout for a policy based on oracle weather data
    pub fn trigger_payout(
        env: Env,
        policy_id: u64,
        severity_bps: u32,
    ) -> Result<i128, ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        let mut policy: Policy = env
            .storage()
            .persistent()
            .get(&DataKey::Policy(policy_id))
            .ok_or(ContractError::PolicyNotFound)?;

        if policy.status != PolicyStatus::Active {
            return Err(ContractError::PolicyNotActive);
        }

        // Calculate graduated payout based on severity
        let multiplier = Self::graduated_payout_multiplier(severity_bps);
        let payout_amount = policy.coverage_amount * multiplier as i128 / 10000;

        policy.status = PolicyStatus::Triggered;
        policy.payout_amount = payout_amount;
        env.storage()
            .persistent()
            .set(&DataKey::Policy(policy_id), &policy);

        events::emit_policy_triggered(&env, policy_id, severity_bps);
        events::emit_payout_processed(&env, policy_id, &policy.holder, payout_amount);

        Ok(payout_amount)
    }

    /// Get a policy by ID
    pub fn get_policy(env: Env, policy_id: u64) -> Result<Policy, ContractError> {
        env.storage()
            .persistent()
            .get(&DataKey::Policy(policy_id))
            .ok_or(ContractError::PolicyNotFound)
    }

    /// Cancel a policy and process refund
    pub fn cancel_policy(env: Env, policy_id: u64) -> Result<i128, ContractError> {
        let mut policy: Policy = env
            .storage()
            .persistent()
            .get(&DataKey::Policy(policy_id))
            .ok_or(ContractError::PolicyNotFound)?;

        policy.holder.require_auth();

        if policy.status != PolicyStatus::Active {
            return Err(ContractError::PolicyNotActive);
        }

        let now = env.ledger().timestamp();
        let total_duration = policy.end_timestamp - policy.start_timestamp;
        let elapsed = now - policy.start_timestamp;
        let remaining_ratio = if elapsed >= total_duration {
            0_i128
        } else {
            ((total_duration - elapsed) as i128 * 10000) / total_duration as i128
        };
        let refund = policy.premium_paid * remaining_ratio / 10000;

        policy.status = PolicyStatus::Cancelled;
        env.storage()
            .persistent()
            .set(&DataKey::Policy(policy_id), &policy);

        events::emit_policy_cancelled(&env, policy_id, refund);

        Ok(refund)
    }

    /// Expire policies past their coverage period
    pub fn expire_policies(env: Env, policy_ids: Vec<u64>) -> Result<u32, ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        let now = env.ledger().timestamp();
        let mut expired_count = 0_u32;

        for policy_id in policy_ids.iter() {
            if let Some(mut policy) = env
                .storage()
                .persistent()
                .get::<DataKey, Policy>(&DataKey::Policy(policy_id))
            {
                if policy.status == PolicyStatus::Active && now > policy.end_timestamp {
                    policy.status = PolicyStatus::Expired;
                    env.storage()
                        .persistent()
                        .set(&DataKey::Policy(policy_id), &policy);
                    events::emit_policy_expired(&env, policy_id);
                    expired_count += 1;
                }
            }
        }

        Ok(expired_count)
    }

    // --- Internal helpers ---

    /// Graduated payout multiplier based on severity (in basis points)
    /// 0-2500 bps (0-25%) severity -> 2500 bps (25%) payout
    /// 2500-5000 bps (25-50%) severity -> 5000 bps (50%) payout
    /// 5000-7500 bps (50-75%) severity -> 7500 bps (75%) payout
    /// 7500-10000 bps (75-100%) severity -> 10000 bps (100%) payout
    fn graduated_payout_multiplier(severity_bps: u32) -> u32 {
        if severity_bps <= 2500 {
            2500
        } else if severity_bps <= 5000 {
            5000
        } else if severity_bps <= 7500 {
            7500
        } else {
            10000
        }
    }
}
