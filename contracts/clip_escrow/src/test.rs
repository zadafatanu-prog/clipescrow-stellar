#![cfg(test)]
extern crate std;

use super::*;
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::{token, Address, BytesN, Env, String};

struct Fixture {
    env: Env,
    client: ClipEscrowClient<'static>,
    token_client: token::Client<'static>,
    brand: Address,
    creator: Address,
    verifier: Address,
    token: Address,
}

fn setup() -> Fixture {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|l| l.timestamp = 1_000);

    let brand = Address::generate(&env);
    let creator = Address::generate(&env);
    let verifier = Address::generate(&env);
    let admin = Address::generate(&env);

    let sac = env.register_stellar_asset_contract_v2(admin.clone());
    let token = sac.address();
    token::StellarAssetClient::new(&env, &token).mint(&brand, &10_000);

    let contract_id = env.register(ClipEscrow, ());
    Fixture {
        client: ClipEscrowClient::new(&env, &contract_id),
        token_client: token::Client::new(&env, &token),
        env,
        brand,
        creator,
        verifier,
        token,
    }
}

fn hash(env: &Env, byte: u8) -> BytesN<32> {
    BytesN::from_array(env, &[byte; 32])
}

fn create(f: &Fixture, id: u64, amount: i128, deadline: u64) {
    f.client.create_campaign(
        &id,
        &f.brand,
        &f.creator,
        &f.verifier,
        &f.token,
        &amount,
        &hash(&f.env, 1),
        &deadline,
    );
}

#[test]
fn pass_releases_funds_to_creator_exactly_once() {
    let f = setup();
    create(&f, 1, 500, 2_000);
    assert_eq!(f.token_client.balance(&f.brand), 9_500);

    f.client.submit(
        &1,
        &f.creator,
        &String::from_str(&f.env, "https://example.com/clip/1"),
        &hash(&f.env, 2),
    );
    f.client.verify(&1, &f.verifier, &true, &hash(&f.env, 3));

    assert_eq!(f.token_client.balance(&f.creator), 500);
    assert_eq!(f.client.get_campaign(&1).status, Status::Released);
    // Second verify must fail: funds move exactly once.
    assert!(f
        .client
        .try_verify(&1, &f.verifier, &true, &hash(&f.env, 3))
        .is_err());
    assert_eq!(f.token_client.balance(&f.creator), 500);
}

#[test]
fn fail_rejects_then_resubmit_can_pass() {
    let f = setup();
    create(&f, 2, 700, 2_000);
    f.client.submit(
        &2,
        &f.creator,
        &String::from_str(&f.env, "https://example.com/clip/bad"),
        &hash(&f.env, 4),
    );
    f.client.verify(&2, &f.verifier, &false, &hash(&f.env, 5));
    assert_eq!(f.client.get_campaign(&2).status, Status::Rejected);
    assert_eq!(f.token_client.balance(&f.creator), 0);

    f.client.submit(
        &2,
        &f.creator,
        &String::from_str(&f.env, "https://example.com/clip/fixed"),
        &hash(&f.env, 6),
    );
    f.client.verify(&2, &f.verifier, &true, &hash(&f.env, 7));
    assert_eq!(f.token_client.balance(&f.creator), 700);
    assert_eq!(f.client.get_campaign(&2).submissions, 2);
}

#[test]
fn expiry_refunds_brand() {
    let f = setup();
    create(&f, 3, 900, 2_000);
    // Too early.
    assert!(f.client.try_refund_expired(&3).is_err());
    f.env.ledger().with_mut(|l| l.timestamp = 2_000);
    f.client.refund_expired(&3);
    assert_eq!(f.token_client.balance(&f.brand), 10_000);
    assert_eq!(f.client.get_campaign(&3).status, Status::Refunded);
}

#[test]
fn only_named_creator_and_verifier_can_act() {
    let f = setup();
    create(&f, 4, 100, 2_000);
    let stranger = Address::generate(&f.env);
    assert!(f
        .client
        .try_submit(
            &4,
            &stranger,
            &String::from_str(&f.env, "https://example.com/x"),
            &hash(&f.env, 8),
        )
        .is_err());
    f.client.submit(
        &4,
        &f.creator,
        &String::from_str(&f.env, "https://example.com/clip/4"),
        &hash(&f.env, 8),
    );
    assert!(f
        .client
        .try_verify(&4, &stranger, &true, &hash(&f.env, 9))
        .is_err());
}

#[test]
fn invalid_inputs_rejected() {
    let f = setup();
    // Zero amount.
    assert!(f
        .client
        .try_create_campaign(
            &5,
            &f.brand,
            &f.creator,
            &f.verifier,
            &f.token,
            &0,
            &hash(&f.env, 1),
            &2_000,
        )
        .is_err());
    // Deadline in the past.
    assert!(f
        .client
        .try_create_campaign(
            &5,
            &f.brand,
            &f.creator,
            &f.verifier,
            &f.token,
            &100,
            &hash(&f.env, 1),
            &500,
        )
        .is_err());
    // Duplicate id.
    create(&f, 5, 100, 2_000);
    assert!(f
        .client
        .try_create_campaign(
            &5,
            &f.brand,
            &f.creator,
            &f.verifier,
            &f.token,
            &100,
            &hash(&f.env, 1),
            &2_000,
        )
        .is_err());
    // Unknown campaign.
    assert!(f.client.try_get_campaign(&99).is_err());
}
