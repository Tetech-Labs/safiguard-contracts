#![no_std]

use soroban_sdk::{contract, contractimpl, Address, Env};

mod errors;
mod events;
mod types;

#[cfg(test)]
mod test;

use errors::ContractError;
use types::{DataKey, PoolConfig, PoolShare, PoolStats};

#[contract]
pub struct RiskPoolContract;

#[contractimpl]
impl RiskPoolContract {
    /// Initialize the risk pool with admin and configuration
    pub fn initialize(
        env: Env,
        admin: Address,
        token_address: Address,
        weather_policy_contract: Address,
        payout_engine_contract: Address,
    ) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::TokenAddress, &token_address);
        env.storage()
            .instance()
            .set(&DataKey::WeatherPolicyContract, &weather_policy_contract);
        env.storage()
            .instance()
            .set(&DataKey::PayoutEngineContract, &payout_engine_contract);

        let config = PoolConfig {
            min_deposit: 100_0000000,    // 100 XLM minimum
            lockup_period: 7 * 86400,    // 7 days
            reserve_ratio: 2000,         // 20% reserve
            min_capital_adequacy: 15000, // 1.5x minimum
        };
        env.storage().instance().set(&DataKey::PoolConfig, &config);

        let stats = PoolStats {
            total_deposits: 0,
            total_shares: 0,
            total_premiums_received: 0,
            total_payouts_released: 0,
            reserve_fund: 0,
            capital_adequacy_ratio: 0,
            share_holders_count: 0,
        };
        env.storage().instance().set(&DataKey::PoolStats, &stats);

        Ok(())
    }

    /// Deposit liquidity into the risk pool and receive shares
    pub fn deposit(env: Env, depositor: Address, amount: i128) -> Result<i128, ContractError> {
        depositor.require_auth();

        let config: PoolConfig = env
            .storage()
            .instance()
            .get(&DataKey::PoolConfig)
            .ok_or(ContractError::NotInitialized)?;

        if amount < config.min_deposit {
            return Err(ContractError::InsufficientDeposit);
        }

        let mut stats: PoolStats = env
            .storage()
            .instance()
            .get(&DataKey::PoolStats)
            .ok_or(ContractError::NotInitialized)?;

        // Calculate shares: if pool is empty, 1:1 ratio; otherwise proportional
        let shares_to_mint = if stats.total_shares == 0 {
            amount
        } else {
            amount * stats.total_shares / stats.total_deposits
        };

        // Update or create share record
        let mut share = env
            .storage()
            .persistent()
            .get::<DataKey, PoolShare>(&DataKey::Share(depositor.clone()))
            .unwrap_or(PoolShare {
                holder: depositor.clone(),
                shares: 0,
                deposit_amount: 0,
                deposit_timestamp: env.ledger().timestamp(),
            });

        share.shares += shares_to_mint;
        share.deposit_amount += amount;
        share.deposit_timestamp = env.ledger().timestamp();

        env.storage()
            .persistent()
            .set(&DataKey::Share(depositor.clone()), &share);

        stats.total_deposits += amount;
        stats.total_shares += shares_to_mint;
        stats.share_holders_count += 1;
        env.storage().instance().set(&DataKey::PoolStats, &stats);

        events::emit_deposit(&env, &depositor, amount, shares_to_mint);

        Ok(shares_to_mint)
    }

    /// Withdraw liquidity by burning shares
    pub fn withdraw(env: Env, holder: Address, shares: i128) -> Result<i128, ContractError> {
        holder.require_auth();

        let config: PoolConfig = env
            .storage()
            .instance()
            .get(&DataKey::PoolConfig)
            .ok_or(ContractError::NotInitialized)?;

        let mut share: PoolShare = env
            .storage()
            .persistent()
            .get(&DataKey::Share(holder.clone()))
            .ok_or(ContractError::ShareNotFound)?;

        if shares > share.shares {
            return Err(ContractError::InsufficientShares);
        }

        // Check lockup period
        let now = env.ledger().timestamp();
        if now < share.deposit_timestamp + config.lockup_period {
            return Err(ContractError::LockupPeriodActive);
        }

        let mut stats: PoolStats = env
            .storage()
            .instance()
            .get(&DataKey::PoolStats)
            .ok_or(ContractError::NotInitialized)?;

        // Calculate withdrawal amount proportional to shares
        let withdrawal_amount = shares * stats.total_deposits / stats.total_shares;

        share.shares -= shares;
        share.deposit_amount -= withdrawal_amount;
        env.storage()
            .persistent()
            .set(&DataKey::Share(holder.clone()), &share);

        stats.total_deposits -= withdrawal_amount;
        stats.total_shares -= shares;
        env.storage().instance().set(&DataKey::PoolStats, &stats);

        events::emit_withdrawal(&env, &holder, shares, withdrawal_amount);

        Ok(withdrawal_amount)
    }

    /// Receive premium payment from a policy purchase
    pub fn receive_premium(env: Env, policy_id: u64, amount: i128) -> Result<(), ContractError> {
        let mut stats: PoolStats = env
            .storage()
            .instance()
            .get(&DataKey::PoolStats)
            .ok_or(ContractError::NotInitialized)?;

        let config: PoolConfig = env
            .storage()
            .instance()
            .get(&DataKey::PoolConfig)
            .ok_or(ContractError::NotInitialized)?;

        // Allocate reserve portion
        let reserve_allocation = amount * config.reserve_ratio as i128 / 10000;
        stats.total_premiums_received += amount;
        stats.total_deposits += amount - reserve_allocation;
        stats.reserve_fund += reserve_allocation;
        env.storage().instance().set(&DataKey::PoolStats, &stats);

        events::emit_premium_received(&env, policy_id, amount);

        Ok(())
    }

    /// Release payout funds for a triggered policy
    pub fn release_payout(env: Env, policy_id: u64, amount: i128) -> Result<(), ContractError> {
        let admin: Address = env
            .storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)?;
        admin.require_auth();

        let mut stats: PoolStats = env
            .storage()
            .instance()
            .get(&DataKey::PoolStats)
            .ok_or(ContractError::NotInitialized)?;

        if amount > stats.total_deposits {
            return Err(ContractError::InsufficientLiquidity);
        }

        stats.total_deposits -= amount;
        stats.total_payouts_released += amount;
        env.storage().instance().set(&DataKey::PoolStats, &stats);

        events::emit_payout_released(&env, policy_id, amount);

        Ok(())
    }

    /// Calculate the current APY for liquidity providers
    pub fn calculate_apy(env: Env) -> Result<u32, ContractError> {
        let stats: PoolStats = env
            .storage()
            .instance()
            .get(&DataKey::PoolStats)
            .ok_or(ContractError::NotInitialized)?;

        if stats.total_deposits == 0 {
            return Ok(0);
        }

        let net_income = stats.total_premiums_received - stats.total_payouts_released;
        let apy_bps = (net_income * 10000 / stats.total_deposits) as u32;

        Ok(apy_bps)
    }

    /// Get current pool statistics
    pub fn get_pool_stats(env: Env) -> PoolStats {
        env.storage()
            .instance()
            .get(&DataKey::PoolStats)
            .unwrap_or(PoolStats {
                total_deposits: 0,
                total_shares: 0,
                total_premiums_received: 0,
                total_payouts_released: 0,
                reserve_fund: 0,
                capital_adequacy_ratio: 0,
                share_holders_count: 0,
            })
    }
}
