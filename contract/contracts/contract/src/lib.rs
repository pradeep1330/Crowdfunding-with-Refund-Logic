#![no_std]
use soroban_sdk::{contract, contracterror, contractimpl, contracttype, token, Address, Env};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum CrowdfundError {
    AlreadyInitialized = 1,
    NotInitialized = 2,
    DeadlinePassed = 3,
    InvalidAmount = 4,
    CampaignStillActive = 5,
    TargetNotMet = 6,
    TargetMetNoRefunds = 7,
    AlreadyClaimed = 8,
    NoFundsToRefund = 9,
}

#[contracttype]
pub enum DataKey {
    Campaign,
    Pledge(Address), 
}

#[contracttype]
pub struct CampaignState {
    pub recipient: Address,
    pub token: Address,
    pub target_amount: i128,
    pub deadline: u64,
    pub total_pledged: i128,
    pub claimed: bool,
}

#[contract]
pub struct CrowdfundContract;

#[contractimpl]
impl CrowdfundContract {
    /// Initialize the campaign settings.
    pub fn init(
        env: Env,
        recipient: Address,
        token: Address,
        target_amount: i128,
        deadline: u64,
    ) -> Result<(), CrowdfundError> {
        if env.storage().instance().has(&DataKey::Campaign) {
            return Err(CrowdfundError::AlreadyInitialized);
        }
        
        let state = CampaignState {
            recipient,
            token,
            target_amount,
            deadline,
            total_pledged: 0,
            claimed: false,
        };
        env.storage().instance().set(&DataKey::Campaign, &state);
        Ok(())
    }

    /// Backers call this to pledge tokens to the campaign.
    pub fn pledge(env: Env, backer: Address, amount: i128) -> Result<(), CrowdfundError> {
        backer.require_auth(); 
        
        let mut state: CampaignState = env.storage().instance()
            .get(&DataKey::Campaign)
            .ok_or(CrowdfundError::NotInitialized)?;
        
        if env.ledger().timestamp() >= state.deadline {
            return Err(CrowdfundError::DeadlinePassed);
        }
        if amount <= 0 {
            return Err(CrowdfundError::InvalidAmount);
        }

        // Transfer from backer to contract
        let token_client = token::Client::new(&env, &state.token);
        token_client.transfer(&backer, &env.current_contract_address(), &amount);

        // Update campaign total
        state.total_pledged += amount;
        env.storage().instance().set(&DataKey::Campaign, &state);

        // Record individual pledge in persistent storage
        let pledge_key = DataKey::Pledge(backer.clone());
        let mut current_pledge: i128 = env.storage().persistent().get(&pledge_key).unwrap_or(0);
        current_pledge += amount;
        env.storage().persistent().set(&pledge_key, &current_pledge);

        Ok(())
    }

    /// Claim funds if the deadline has passed and the target is met.
    pub fn claim(env: Env) -> Result<(), CrowdfundError> {
        let mut state: CampaignState = env.storage().instance()
            .get(&DataKey::Campaign)
            .ok_or(CrowdfundError::NotInitialized)?;
        
        if env.ledger().timestamp() < state.deadline {
            return Err(CrowdfundError::CampaignStillActive);
        }
        if state.total_pledged < state.target_amount {
            return Err(CrowdfundError::TargetNotMet);
        }
        if state.claimed {
            return Err(CrowdfundError::AlreadyClaimed);
        }

        // Mark as claimed before the interaction (re-entrancy protection)
        state.claimed = true;
        env.storage().instance().set(&DataKey::Campaign, &state);

        let token_client = token::Client::new(&env, &state.token);
        token_client.transfer(&env.current_contract_address(), &state.recipient, &state.total_pledged);

        Ok(())
    }

    /// Refund tokens to a backer if the campaign failed to meet its target.
    pub fn refund(env: Env, backer: Address) -> Result<(), CrowdfundError> {
        let state: CampaignState = env.storage().instance()
            .get(&DataKey::Campaign)
            .ok_or(CrowdfundError::NotInitialized)?;
        
        if env.ledger().timestamp() < state.deadline {
            return Err(CrowdfundError::CampaignStillActive);
        }
        if state.total_pledged >= state.target_amount {
            return Err(CrowdfundError::TargetMetNoRefunds);
        }

        let pledge_key = DataKey::Pledge(backer.clone());
        let amount: i128 = env.storage().persistent().get(&pledge_key).unwrap_or(0);
        
        if amount <= 0 {
            return Err(CrowdfundError::NoFundsToRefund);
        }

        // Reset pledge to zero before transfer
        env.storage().persistent().set(&pledge_key, &0i128);

        let token_client = token::Client::new(&env, &state.token);
        token_client.transfer(&env.current_contract_address(), &backer, &amount);

        Ok(())
    }

    /// Read-only function to check how much a specific address has pledged.
    pub fn get_pledge(env: Env, backer: Address) -> i128 {
        let pledge_key = DataKey::Pledge(backer);
        env.storage().persistent().get(&pledge_key).unwrap_or(0)
    }
}