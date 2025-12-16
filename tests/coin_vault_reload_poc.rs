use solana_program::program_pack::Pack;
use solana_program::pubkey::Pubkey;
use spl_token::state::Account as TokenAccount;

fn make_token_account_data(amount: u64) -> Vec<u8> {
    let mint = Pubkey::new_unique();
    let owner = Pubkey::new_unique();

    let account = TokenAccount {
        mint,
        owner,
        amount,
        delegate: solana_program::program_option::COption::None,
        state: spl_token::state::AccountState::Initialized,
        is_native: solana_program::program_option::COption::None,
        delegated_amount: 0,
        close_authority: solana_program::program_option::COption::None,
    };

    let mut data = vec![0u8; TokenAccount::LEN];
    TokenAccount::pack(account, &mut data).expect("pack token account");
    data
}

#[test]
fn poc_coin_vault_reload_reads_wrong_account() {
    // Simulate distinct vaults with clearly different balances.
    let pc_vault_data = make_token_account_data(1);
    let coin_vault_data = make_token_account_data(1_000_000);

    let pc_vault = TokenAccount::unpack(&pc_vault_data).expect("unpack pc vault");
    let coin_vault_correct = TokenAccount::unpack(&coin_vault_data).expect("unpack coin vault");

    // This matches the buggy pattern in Raydium AMM's `do_place_orders` reload block,
    // where the code unpacks the coin vault from `amm_pc_vault_info`.
    let coin_vault_bug = TokenAccount::unpack(&pc_vault_data).expect("unpack coin vault (bug)");

    assert_eq!(coin_vault_bug.amount, pc_vault.amount);
    assert_ne!(coin_vault_bug.amount, coin_vault_correct.amount);

    // Demonstrate downstream effect: coin_avaliable becomes derived from the PC vault.
    let open_orders_native_coin_free: u64 = 0;
    let need_take_pnl_coin: u64 = 0;

    let coin_avaliable_bug = coin_vault_bug
        .amount
        .checked_add(open_orders_native_coin_free)
        .unwrap()
        .checked_sub(need_take_pnl_coin)
        .unwrap();

    let coin_avaliable_correct = coin_vault_correct
        .amount
        .checked_add(open_orders_native_coin_free)
        .unwrap()
        .checked_sub(need_take_pnl_coin)
        .unwrap();

    assert_eq!(coin_avaliable_bug, 1);
    assert_eq!(coin_avaliable_correct, 1_000_000);
}
