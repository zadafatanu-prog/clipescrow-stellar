#![no_std]
//! ClipEscrow: brief-gated creator campaign escrow on Stellar (Soroban).
//!
//! Flow:
//! 1. Brand creates a campaign, locking `amount` of a SEP-41 token
//!    (for example the native XLM Stellar Asset Contract on testnet)
//!    in this contract. The campaign brief (required caption line,
//!    hashtag, asset tag) is committed on-chain as `brief_hash`,
//!    a SHA-256 hash of the canonical brief text.
//! 2. The named creator submits a clip URL plus `caption_hash`,
//!    the SHA-256 hash of the exact caption they posted.
//! 3. The named verifier checks the clip against the brief off-chain
//!    (deterministic checks: caption line present, hashtag present,
//!    URL reachable) and calls `verify` with pass or fail plus an
//!    `evidence_hash` committing to the check transcript.
//!    Pass releases the locked amount to the creator.
//!    Fail marks the campaign rejected; the creator may resubmit
//!    before the deadline.
//! 4. After the deadline, anyone may call `refund_expired` to return
//!    still-locked funds to the brand.
//!
//! Trust model, stated honestly: the verifier is a named address chosen
//! by the brand at campaign creation. The contract enforces who may
//! release, that funds move exactly once, and that every decision is
//! committed with a hash. It does not fetch TikTok itself. Roadmap:
//! threshold verifiers and signed platform attestations.

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, BytesN,
    Env, String,
};

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum Error {
    CampaignExists = 1,
    CampaignNotFound = 2,
    InvalidAmount = 3,
    InvalidDeadline = 4,
    DeadlinePassed = 5,
    DeadlineNotReached = 6,
    WrongStatus = 7,
    NotCreator = 8,
    NotVerifier = 9,
    EmptyUrl = 10,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Status {
    Funded = 0,
    Submitted = 1,
    Rejected = 2,
    Released = 3,
    Refunded = 4,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Campaign {
    pub brand: Address,
    pub creator: Address,
    pub verifier: Address,
    pub token: Address,
    pub amount: i128,
    /// SHA-256 of canonical brief text: caption line, hashtag, asset tag.
    pub brief_hash: BytesN<32>,
    /// Unix timestamp. Submissions and verification must land before it.
    pub deadline: u64,
    pub status: Status,
    /// SHA-256 of the exact caption text the creator submitted.
    pub caption_hash: Option<BytesN<32>>,
    /// SHA-256 of verifier check transcript for the latest decision.
    pub evidence_hash: Option<BytesN<32>>,
    pub submissions: u32,
}

#[contracttype]
#[derive(Clone)]
enum DataKey {
    Campaign(u64),
    ClipUrl(u64),
}

#[contract]
pub struct ClipEscrow;

#[contractimpl]
impl ClipEscrow {
    /// Create and fund a campaign. Brand authorizes and pays `amount`
    /// of `token` into this contract in the same transaction.
    pub fn create_campaign(
        env: Env,
        id: u64,
        brand: Address,
        creator: Address,
        verifier: Address,
        token: Address,
        amount: i128,
        brief_hash: BytesN<32>,
        deadline: u64,
    ) -> Result<(), Error> {
        brand.require_auth();
        if amount <= 0 {
            return Err(Error::InvalidAmount);
        }
        if deadline <= env.ledger().timestamp() {
            return Err(Error::InvalidDeadline);
        }
        let key = DataKey::Campaign(id);
        if env.storage().persistent().has(&key) {
            return Err(Error::CampaignExists);
        }

        token::Client::new(&env, &token).transfer(
            &brand,
            &env.current_contract_address(),
            &amount,
        );

        let campaign = Campaign {
            brand: brand.clone(),
            creator,
            verifier,
            token,
            amount,
            brief_hash,
            deadline,
            status: Status::Funded,
            caption_hash: None,
            evidence_hash: None,
            submissions: 0,
        };
        env.storage().persistent().set(&key, &campaign);
        env.events()
            .publish((symbol_short!("created"), id), (brand, amount, deadline));
        Ok(())
    }

    /// Creator submits (or resubmits after a rejection) a clip.
    pub fn submit(
        env: Env,
        id: u64,
        creator: Address,
        clip_url: String,
        caption_hash: BytesN<32>,
    ) -> Result<(), Error> {
        creator.require_auth();
        if clip_url.is_empty() {
            return Err(Error::EmptyUrl);
        }
        let mut campaign = Self::load(&env, id)?;
        if campaign.creator != creator {
            return Err(Error::NotCreator);
        }
        if env.ledger().timestamp() >= campaign.deadline {
            return Err(Error::DeadlinePassed);
        }
        if campaign.status != Status::Funded && campaign.status != Status::Rejected {
            return Err(Error::WrongStatus);
        }
        campaign.status = Status::Submitted;
        campaign.caption_hash = Some(caption_hash);
        campaign.submissions += 1;
        env.storage()
            .persistent()
            .set(&DataKey::Campaign(id), &campaign);
        env.storage()
            .persistent()
            .set(&DataKey::ClipUrl(id), &clip_url);
        env.events()
            .publish((symbol_short!("submit"), id), campaign.submissions);
        Ok(())
    }

    /// Verifier decision. Pass releases funds to the creator exactly
    /// once. Fail rejects; creator may resubmit before the deadline.
    pub fn verify(
        env: Env,
        id: u64,
        verifier: Address,
        passed: bool,
        evidence_hash: BytesN<32>,
    ) -> Result<(), Error> {
        verifier.require_auth();
        let mut campaign = Self::load(&env, id)?;
        if campaign.verifier != verifier {
            return Err(Error::NotVerifier);
        }
        if campaign.status != Status::Submitted {
            return Err(Error::WrongStatus);
        }
        if env.ledger().timestamp() >= campaign.deadline {
            return Err(Error::DeadlinePassed);
        }
        campaign.evidence_hash = Some(evidence_hash);
        if passed {
            campaign.status = Status::Released;
            env.storage()
                .persistent()
                .set(&DataKey::Campaign(id), &campaign);
            token::Client::new(&env, &campaign.token).transfer(
                &env.current_contract_address(),
                &campaign.creator,
                &campaign.amount,
            );
            env.events()
                .publish((symbol_short!("released"), id), campaign.amount);
        } else {
            campaign.status = Status::Rejected;
            env.storage()
                .persistent()
                .set(&DataKey::Campaign(id), &campaign);
            env.events().publish((symbol_short!("rejected"), id), ());
        }
        Ok(())
    }

    /// After the deadline, return still-locked funds to the brand.
    /// Callable by anyone; destination is fixed at creation.
    pub fn refund_expired(env: Env, id: u64) -> Result<(), Error> {
        let mut campaign = Self::load(&env, id)?;
        if env.ledger().timestamp() < campaign.deadline {
            return Err(Error::DeadlineNotReached);
        }
        if campaign.status == Status::Released || campaign.status == Status::Refunded {
            return Err(Error::WrongStatus);
        }
        campaign.status = Status::Refunded;
        env.storage()
            .persistent()
            .set(&DataKey::Campaign(id), &campaign);
        token::Client::new(&env, &campaign.token).transfer(
            &env.current_contract_address(),
            &campaign.brand,
            &campaign.amount,
        );
        env.events()
            .publish((symbol_short!("refunded"), id), campaign.amount);
        Ok(())
    }

    pub fn get_campaign(env: Env, id: u64) -> Result<Campaign, Error> {
        Self::load(&env, id)
    }

    pub fn get_clip_url(env: Env, id: u64) -> Option<String> {
        env.storage().persistent().get(&DataKey::ClipUrl(id))
    }

    fn load(env: &Env, id: u64) -> Result<Campaign, Error> {
        env.storage()
            .persistent()
            .get(&DataKey::Campaign(id))
            .ok_or(Error::CampaignNotFound)
    }
}

#[cfg(test)]
mod test;
