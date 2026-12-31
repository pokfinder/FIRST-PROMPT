use solana_account::Account;
use solana_clock::Clock;
use solana_instruction::{AccountMeta, Instruction};
use solana_keypair::Keypair;
use solana_program_test::{BanksClientError, ProgramTest, ProgramTestContext};
use solana_pubkey::Pubkey;
use solana_sdk_ids::system_program;
use solana_signer::Signer;
use solana_transaction::Transaction;
const OPEN: i64 = 1798779600;
fn claim(id: Pubkey, payer: Pubkey, wallet: Pubkey) -> Instruction {
    let state = Pubkey::find_program_address(&[b"distribution"], &id).0;
    let receipt = Pubkey::find_program_address(&[b"receipt", wallet.as_ref()], &id).0;
    Instruction {
        program_id: id,
        accounts: vec![
            AccountMeta::new(payer, true),
            AccountMeta::new(state, false),
            AccountMeta::new_readonly(wallet, true),
            AccountMeta::new(receipt, false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
        data: vec![1],
    }
}
async fn submit(c: &mut ProgramTestContext, id: Pubkey, w: &Keypair) -> bool {
    let ix = claim(id, c.payer.pubkey(), w.pubkey());
    let hash = c.banks_client.get_latest_blockhash().await.unwrap();
    let tx =
        Transaction::new_signed_with_payer(&[ix], Some(&c.payer.pubkey()), &[&c.payer, w], hash);
    c.banks_client.process_transaction(tx).await.is_ok()
}
#[tokio::test]
async fn final_pass_and_prefunding() {
    let id = Pubkey::new_unique();
    let a = Keypair::new();
    let b = Keypair::new();
    let state = Pubkey::find_program_address(&[b"distribution"], &id).0;
    let receipt = Pubkey::find_program_address(&[b"receipt", a.pubkey().as_ref()], &id).0;
    let mut t = test_program(id);
    t.add_account(
        state,
        Account {
            lamports: 10_000_000,
            data: 2026u16.to_le_bytes().to_vec(),
            owner: id,
            executable: false,
            rent_epoch: 0,
        },
    );
    for w in [&a, &b] {
        t.add_account(
            w.pubkey(),
            Account {
                lamports: 10_000_000,
                data: vec![],
                owner: system_program::id(),
                executable: false,
                rent_epoch: 0,
            },
        );
    }
    t.add_account(
        receipt,
        Account {
            lamports: 10_000_000,
            data: vec![],
            owner: system_program::id(),
            executable: false,
            rent_epoch: 0,
        },
    );
    let mut c = t.start_with_context().await;
    let mut clock: Clock = c.banks_client.get_sysvar().await.unwrap();
    clock.unix_timestamp = OPEN - 1;
    c.set_sysvar(&clock);
    assert!(!submit(&mut c, id, &a).await);
    clock.unix_timestamp = OPEN;
    c.set_sysvar(&clock);
    // Distinct blockhash avoids replay of the earlier failed transaction.
    c.warp_to_slot(100).unwrap();
    clock.slot = 100;
    c.set_sysvar(&clock);
    assert!(submit(&mut c, id, &a).await);
    assert!(!submit(&mut c, id, &b).await);
    let s = c.banks_client.get_account(state).await.unwrap().unwrap();
    assert_eq!(s.data, 2027u16.to_le_bytes());
    let r = c.banks_client.get_account(receipt).await.unwrap().unwrap();
    assert_eq!(r.owner, id);
    assert_eq!(&r.data[..32], a.pubkey().as_ref());
    assert_eq!(&r.data[32..], &2027u16.to_le_bytes());
}

#[tokio::test]
async fn duplicate_and_atomic_rollback() {
    let id = Pubkey::new_unique();
    let a = Keypair::new();
    let b = Keypair::new();
    let state = Pubkey::find_program_address(&[b"distribution"], &id).0;
    let receipt = Pubkey::find_program_address(&[b"receipt", b.pubkey().as_ref()], &id).0;
    let mut t = test_program(id);
    t.add_account(
        state,
        Account {
            lamports: 10_000_000,
            data: 0u16.to_le_bytes().to_vec(),
            owner: id,
            executable: false,
            rent_epoch: 0,
        },
    );
    for w in [&a, &b] {
        t.add_account(
            w.pubkey(),
            Account {
                lamports: 10_000_000,
                data: vec![],
                owner: system_program::id(),
                executable: false,
                rent_epoch: 0,
            },
        );
    }
    let mut c = t.start_with_context().await;
    let mut clock: Clock = c.banks_client.get_sysvar().await.unwrap();
    clock.unix_timestamp = OPEN;
    c.set_sysvar(&clock);
    assert!(submit(&mut c, id, &a).await);
    c.warp_to_slot(100).unwrap();
    clock.slot = 100;
    c.set_sysvar(&clock);
    assert!(!submit(&mut c, id, &a).await);
    assert_eq!(
        c.banks_client
            .get_account(state)
            .await
            .unwrap()
            .unwrap()
            .data,
        1u16.to_le_bytes()
    );
    let ix = claim(id, c.payer.pubkey(), b.pubkey());
    let bad = Instruction {
        program_id: id,
        accounts: ix.accounts.clone(),
        data: vec![255],
    };
    let hash = c.banks_client.get_latest_blockhash().await.unwrap();
    let tx = Transaction::new_signed_with_payer(
        &[ix, bad],
        Some(&c.payer.pubkey()),
        &[&c.payer, &b],
        hash,
    );
    assert!(c.banks_client.process_transaction(tx).await.is_err());
    assert_eq!(
        c.banks_client
            .get_account(state)
            .await
            .unwrap()
            .unwrap()
            .data,
        1u16.to_le_bytes()
    );
    assert!(c.banks_client.get_account(receipt).await.unwrap().is_none());
    assert!(submit(&mut c, id, &b).await);
    assert_eq!(
        c.banks_client
            .get_account(state)
            .await
            .unwrap()
            .unwrap()
            .data,
        2u16.to_le_bytes()
    );
}

#[tokio::test]
async fn competing_final_pass() {
    let id = Pubkey::new_unique();
    let a = Keypair::new();
    let b = Keypair::new();
    let state = Pubkey::find_program_address(&[b"distribution"], &id).0;
    let mut t = test_program(id);
    t.add_account(
        state,
        Account {
            lamports: 10_000_000,
            data: 2026u16.to_le_bytes().to_vec(),
            owner: id,
            executable: false,
            rent_epoch: 0,
        },
    );
    for w in [&a, &b] {
        t.add_account(
            w.pubkey(),
            Account {
                lamports: 10_000_000,
                data: vec![],
                owner: system_program::id(),
                executable: false,
                rent_epoch: 0,
            },
        );
    }
    let c = t.start_with_context().await;
    let mut clock: Clock = c.banks_client.get_sysvar().await.unwrap();
    clock.unix_timestamp = OPEN;
    c.set_sysvar(&clock);
    let hash = c.banks_client.get_latest_blockhash().await.unwrap();
    let txa = Transaction::new_signed_with_payer(
        &[claim(id, a.pubkey(), a.pubkey())],
        Some(&a.pubkey()),
        &[&a],
        hash,
    );
    let txb = Transaction::new_signed_with_payer(
        &[claim(id, b.pubkey(), b.pubkey())],
        Some(&b.pubkey()),
        &[&b],
        hash,
    );
    let other = c.banks_client.clone();
    let (ra, rb) = tokio::join!(
        c.banks_client.process_transaction(txa),
        other.process_transaction(txb)
    );
    assert_ne!(ra.is_ok(), rb.is_ok());
    assert_eq!(
        c.banks_client
            .get_account(state)
            .await
            .unwrap()
            .unwrap()
            .data,
        2027u16.to_le_bytes()
    );
    for (w, ok) in [(&a, ra.is_ok()), (&b, rb.is_ok())] {
        let key = Pubkey::find_program_address(&[b"receipt", w.pubkey().as_ref()], &id).0;
        assert_eq!(c.banks_client.get_account(key).await.unwrap().is_some(), ok);
    }
}

fn test_program(id: Pubkey) -> ProgramTest {
    assert!(
        std::env::var_os("BPF_OUT_DIR").is_some(),
        "compiled candidate SBF is required"
    );
    ProgramTest::new("first_prompt", id, None)
}

#[tokio::test]
async fn lean_reference_vectors() {
    let path = std::env::var("FIRST_PROMPT_VECTORS").expect("Lean-generated vectors required");
    let vectors = std::fs::read_to_string(path).unwrap();
    let mut seen = 0;
    for line in vectors.lines() {
        let v: Vec<i64> = line.split(',').map(|x| x.parse().unwrap()).collect();
        assert_eq!(v.len(), 5);
        let (now, n, dup, err, next) = (v[0], v[1] as u16, v[2] != 0, v[3] as u32, v[4] as u16);
        let id = Pubkey::new_unique();
        let w = Keypair::new();
        let state = Pubkey::find_program_address(&[b"distribution"], &id).0;
        let receipt = Pubkey::find_program_address(&[b"receipt", w.pubkey().as_ref()], &id).0;
        let mut t = test_program(id);
        t.add_account(
            state,
            Account {
                lamports: 10_000_000,
                data: n.to_le_bytes().to_vec(),
                owner: id,
                executable: false,
                rent_epoch: 0,
            },
        );
        t.add_account(
            w.pubkey(),
            Account {
                lamports: 10_000_000,
                data: vec![],
                owner: system_program::id(),
                executable: false,
                rent_epoch: 0,
            },
        );
        if dup {
            let mut data = w.pubkey().to_bytes().to_vec();
            data.extend_from_slice(&1u16.to_le_bytes());
            t.add_account(
                receipt,
                Account {
                    lamports: 10_000_000,
                    data,
                    owner: id,
                    executable: false,
                    rent_epoch: 0,
                },
            );
        }
        let c = t.start_with_context().await;
        let mut clock: Clock = c.banks_client.get_sysvar().await.unwrap();
        clock.unix_timestamp = now;
        c.set_sysvar(&clock);
        let hash = c.banks_client.get_latest_blockhash().await.unwrap();
        let tx = Transaction::new_signed_with_payer(
            &[claim(id, c.payer.pubkey(), w.pubkey())],
            Some(&c.payer.pubkey()),
            &[&c.payer, &w],
            hash,
        );
        let result = c.banks_client.process_transaction(tx).await;
        if err == 0 {
            assert!(result.is_ok(), "{line}: {result:?}");
        } else {
            assert_ix(result, InstructionError::Custom(err));
        }
        assert_eq!(
            c.banks_client
                .get_account(state)
                .await
                .unwrap()
                .unwrap()
                .data,
            next.to_le_bytes(),
            "{line}"
        );
        let r = c.banks_client.get_account(receipt).await.unwrap();
        assert_eq!(r.is_some(), dup || err == 0, "{line}");
        if err == 0 {
            let r = r.unwrap();
            assert_eq!(r.owner, id);
            assert_eq!(&r.data[..32], w.pubkey().as_ref());
            assert_eq!(&r.data[32..], &next.to_le_bytes());
        }
        seen += 1;
    }
    assert_eq!(seen, 24);
}

// Security regression cases: transaction error codes and persistent state are
// inspected rather than treating any failure (e.g. a bad signature) as success.
use solana_instruction_error::InstructionError;
use solana_transaction_error::TransactionError;

fn account(owner: Pubkey, data: Vec<u8>, lamports: u64) -> Account {
    Account {
        owner,
        data,
        lamports,
        executable: false,
        rent_epoch: 0,
    }
}
fn fund(t: &mut ProgramTest, key: Pubkey) {
    t.add_account(key, account(system_program::id(), vec![], 10_000_000));
}
fn state_key(id: Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"distribution"], &id).0
}
fn receipt_key(id: Pubkey, wallet: Pubkey) -> Pubkey {
    Pubkey::find_program_address(&[b"receipt", wallet.as_ref()], &id).0
}
fn initialize(id: Pubkey, payer: Pubkey) -> Instruction {
    Instruction {
        program_id: id,
        accounts: vec![
            AccountMeta::new(payer, true),
            AccountMeta::new(state_key(id), false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
        data: vec![0],
    }
}
async fn transact(
    c: &ProgramTestContext,
    ix: Vec<Instruction>,
    extra: &[&Keypair],
) -> Result<(), BanksClientError> {
    let hash = c.banks_client.get_latest_blockhash().await.unwrap();
    let mut signers = vec![&c.payer];
    signers.extend_from_slice(extra);
    let tx = Transaction::new_signed_with_payer(&ix, Some(&c.payer.pubkey()), &signers, hash);
    c.banks_client.process_transaction(tx).await
}
fn assert_ix(result: Result<(), BanksClientError>, expected: InstructionError) {
    match result {
        Err(BanksClientError::TransactionError(TransactionError::InstructionError(0, actual))) => {
            assert_eq!(actual, expected)
        }
        other => panic!("expected instruction error {expected:?}; got {other:?}"),
    }
}
async fn open_clock(c: &ProgramTestContext) {
    let mut clock: Clock = c.banks_client.get_sysvar().await.unwrap();
    clock.unix_timestamp = OPEN;
    c.set_sysvar(&clock);
}
async fn assert_distribution(c: &ProgramTestContext, id: Pubkey, count: u16) {
    let state = c
        .banks_client
        .get_account(state_key(id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(state.owner, id);
    assert_eq!(state.data, count.to_le_bytes());
}

#[tokio::test]
async fn initialize_fresh_and_prefunded_and_reject_reinit() {
    for prefunded in [false, true] {
        let id = Pubkey::new_unique();
        let w = Keypair::new();
        let mut t = test_program(id);
        fund(&mut t, w.pubkey());
        if prefunded {
            t.add_account(
                state_key(id),
                account(system_program::id(), vec![], 10_000_000),
            );
        }
        let mut c = t.start_with_context().await;
        let ix = initialize(id, c.payer.pubkey());
        transact(&c, vec![ix.clone()], &[]).await.unwrap();
        assert_distribution(&c, id, 0).await;
        let initialized = c
            .banks_client
            .get_account(state_key(id))
            .await
            .unwrap()
            .unwrap();
        if prefunded {
            assert_eq!(initialized.lamports, 10_000_000);
        } else {
            assert!(initialized.lamports > 0);
        }
        c.warp_to_slot(100).unwrap();
        open_clock(&c).await;
        transact(&c, vec![claim(id, c.payer.pubkey(), w.pubkey())], &[&w])
            .await
            .unwrap();
        assert_distribution(&c, id, 1).await;
        assert_ix(
            transact(&c, vec![ix], &[]).await,
            InstructionError::InvalidArgument,
        );
        assert_distribution(&c, id, 1).await;
        let receipt = c
            .banks_client
            .get_account(receipt_key(id, w.pubkey()))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(receipt.owner, id);
        assert_eq!(
            receipt.data,
            [w.pubkey().as_ref(), &1u16.to_le_bytes()].concat()
        );
    }
}

#[tokio::test]
async fn rejected_accounts_and_instruction_shape_leave_state_unchanged() {
    let id = Pubkey::new_unique();
    let w = Keypair::new();
    let sponsor = Keypair::new();
    let fake = Pubkey::new_unique();
    let wrong_state = Pubkey::new_unique();
    let wrong_receipt = Pubkey::new_unique();
    let mut t = test_program(id);
    fund(&mut t, w.pubkey());
    fund(&mut t, sponsor.pubkey());
    fund(&mut t, fake);
    t.add_account(
        state_key(id),
        account(id, 0u16.to_le_bytes().to_vec(), 10_000_000),
    );
    t.add_account(
        wrong_state,
        account(id, 0u16.to_le_bytes().to_vec(), 10_000_000),
    );
    fund(&mut t, wrong_receipt);
    let c = t.start_with_context().await;
    open_clock(&c).await;
    let base = claim(id, c.payer.pubkey(), w.pubkey());
    let mut cases = Vec::new();
    let mut ix = base.clone();
    ix.accounts[2].is_signer = false;
    cases.push((ix, false, false, InstructionError::InvalidArgument));
    let mut ix = base.clone();
    ix.accounts[0] = AccountMeta::new(sponsor.pubkey(), false);
    cases.push((ix, true, false, InstructionError::InvalidArgument));
    let mut ix = base.clone();
    ix.accounts[0] = AccountMeta::new_readonly(sponsor.pubkey(), true);
    cases.push((ix, true, true, InstructionError::InvalidArgument));
    let mut ix = base.clone();
    ix.accounts[1].is_writable = false;
    cases.push((ix, true, false, InstructionError::InvalidArgument));
    let mut ix = base.clone();
    ix.accounts[3].is_writable = false;
    cases.push((ix, true, false, InstructionError::InvalidArgument));
    let mut ix = base.clone();
    ix.accounts[1].pubkey = wrong_state;
    cases.push((ix, true, false, InstructionError::InvalidArgument));
    let mut ix = base.clone();
    ix.accounts[3].pubkey = wrong_receipt;
    cases.push((ix, true, false, InstructionError::Custom(2)));
    let mut ix = base.clone();
    ix.accounts[4].pubkey = fake;
    cases.push((ix, true, false, InstructionError::InvalidArgument));
    let mut ix = base.clone();
    ix.accounts.truncate(4);
    cases.push((
        ix,
        true,
        false,
        InstructionError::from(solana_instruction_error::NOT_ENOUGH_ACCOUNT_KEYS),
    ));
    let mut ix = base.clone();
    ix.data = vec![1, 0];
    cases.push((ix, true, false, InstructionError::InvalidInstructionData));
    let mut ix = base.clone();
    ix.data.clear();
    cases.push((ix, true, false, InstructionError::InvalidInstructionData));
    for (ix, wallet, signer, error) in cases {
        let mut extra = Vec::new();
        if wallet {
            extra.push(&w);
        }
        if signer {
            extra.push(&sponsor);
        }
        assert_ix(transact(&c, vec![ix], &extra).await, error);
        assert_distribution(&c, id, 0).await;
        assert!(c
            .banks_client
            .get_account(receipt_key(id, w.pubkey()))
            .await
            .unwrap()
            .is_none());
    }
}

#[tokio::test]
async fn wrong_state_and_receipt_owner_or_size_are_rejected() {
    for (state_owner_is_program, state_data, receipt_owner_is_system, receipt_data, expected) in [
        (
            false,
            vec![0, 0],
            true,
            vec![],
            InstructionError::InvalidArgument,
        ),
        (
            true,
            vec![0],
            true,
            vec![],
            InstructionError::InvalidArgument,
        ),
        (
            true,
            vec![0, 0, 0],
            true,
            vec![],
            InstructionError::InvalidArgument,
        ),
        (true, vec![0, 0], false, vec![], InstructionError::Custom(2)),
        (true, vec![0, 0], true, vec![1], InstructionError::Custom(2)),
    ] {
        let id = Pubkey::new_unique();
        let w = Keypair::new();
        let s = account(
            if state_owner_is_program {
                id
            } else {
                system_program::id()
            },
            state_data,
            10_000_000,
        );
        let r = account(
            if receipt_owner_is_system {
                system_program::id()
            } else {
                Pubkey::new_unique()
            },
            receipt_data,
            10_000_000,
        );
        let mut t = test_program(id);
        fund(&mut t, w.pubkey());
        t.add_account(state_key(id), s.clone());
        t.add_account(receipt_key(id, w.pubkey()), r.clone());
        let c = t.start_with_context().await;
        open_clock(&c).await;
        assert_ix(
            transact(&c, vec![claim(id, c.payer.pubkey(), w.pubkey())], &[&w]).await,
            expected,
        );
        let a = c
            .banks_client
            .get_account(state_key(id))
            .await
            .unwrap()
            .unwrap();
        let b = c
            .banks_client
            .get_account(receipt_key(id, w.pubkey()))
            .await
            .unwrap()
            .unwrap();
        assert_eq!((a.owner, a.data, a.lamports), (s.owner, s.data, s.lamports));
        assert_eq!((b.owner, b.data, b.lamports), (r.owner, r.data, r.lamports));
    }
}

#[tokio::test]
async fn insufficient_payer_funds_roll_back_receipt_and_state() {
    let id = Pubkey::new_unique();
    let w = Keypair::new();
    let sponsor = Keypair::new();
    let mut t = test_program(id);
    fund(&mut t, w.pubkey());
    t.add_account(sponsor.pubkey(), account(system_program::id(), vec![], 1));
    t.add_account(
        state_key(id),
        account(id, 0u16.to_le_bytes().to_vec(), 10_000_000),
    );
    let c = t.start_with_context().await;
    open_clock(&c).await;
    let result = transact(
        &c,
        vec![claim(id, sponsor.pubkey(), w.pubkey())],
        &[&sponsor, &w],
    )
    .await;
    assert!(
        matches!(
            result,
            Err(BanksClientError::TransactionError(
                TransactionError::InstructionError(0, _)
            ))
        ),
        "{result:?}"
    );
    assert_distribution(&c, id, 0).await;
    assert!(c
        .banks_client
        .get_account(receipt_key(id, w.pubkey()))
        .await
        .unwrap()
        .is_none());
    assert_eq!(
        c.banks_client
            .get_account(sponsor.pubkey())
            .await
            .unwrap()
            .unwrap()
            .lamports,
        1
    );
}

#[tokio::test]
async fn corrupt_count_above_cap_cannot_wrap_or_issue_receipt() {
    let id = Pubkey::new_unique();
    let w = Keypair::new();
    let mut t = test_program(id);
    fund(&mut t, w.pubkey());
    t.add_account(
        state_key(id),
        account(id, u16::MAX.to_le_bytes().to_vec(), 10_000_000),
    );
    let c = t.start_with_context().await;
    open_clock(&c).await;
    assert_ix(
        transact(&c, vec![claim(id, c.payer.pubkey(), w.pubkey())], &[&w]).await,
        InstructionError::Custom(3),
    );
    assert_distribution(&c, id, u16::MAX).await;
    assert!(c
        .banks_client
        .get_account(receipt_key(id, w.pubkey()))
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn partially_prefunded_receipt_is_topped_up_and_keeps_identity() {
    let id = Pubkey::new_unique();
    let w = Keypair::new();
    let mut t = test_program(id);
    fund(&mut t, w.pubkey());
    t.add_account(
        state_key(id),
        account(id, 0u16.to_le_bytes().to_vec(), 10_000_000),
    );
    t.add_account(
        receipt_key(id, w.pubkey()),
        account(system_program::id(), vec![], 1),
    );
    let c = t.start_with_context().await;
    open_clock(&c).await;
    transact(&c, vec![claim(id, c.payer.pubkey(), w.pubkey())], &[&w])
        .await
        .unwrap();
    assert_distribution(&c, id, 1).await;
    let r = c
        .banks_client
        .get_account(receipt_key(id, w.pubkey()))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(r.owner, id);
    assert_eq!(r.data, [w.pubkey().as_ref(), &1u16.to_le_bytes()].concat());
    assert!(r.lamports > 1);
}
