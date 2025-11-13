#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, Address, symbol_short};

// Loan request structure
#[contracttype]
#[derive(Clone)]
pub struct LoanRequest {
    pub loan_id: u64,
    pub borrower: Address,
    pub amount: i128,
    pub interest_rate: u64, // in basis points (e.g., 500 = 5%)
    pub duration: u64,      // in days
    pub is_funded: bool,
    pub created_at: u64,
}

// Platform statistics
#[contracttype]
#[derive(Clone)]
pub struct PlatformStats {
    pub total_loans: u64,
    pub active_loans: u64,
    pub funded_loans: u64,
    pub total_volume: i128,
}

// Storage keys
const LOAN_COUNT: Symbol = symbol_short!("LOANC");
const STATS: Symbol = symbol_short!("STATS");

// Mapping loan_id to LoanRequest
#[contracttype]
pub enum LoanBook {
    Loan(u64)
}

#[contract]
pub struct P2PLendingContract;

#[contractimpl]
impl P2PLendingContract {

    // Function 1: Create a loan request
    pub fn create_loan(
        env: Env,
        borrower: Address,
        amount: i128,
        interest_rate: u64,
        duration: u64
    ) -> u64 {
        // Verify the borrower
        borrower.require_auth();
        
        // Validate inputs
        if amount <= 0 {
            log!(&env, "Loan amount must be positive");
            panic!("Invalid loan amount");
        }
        
        if interest_rate > 10000 {
            log!(&env, "Interest rate cannot exceed 100%");
            panic!("Invalid interest rate");
        }

        // Get and increment loan counter
        let mut loan_count: u64 = env.storage().instance().get(&LOAN_COUNT).unwrap_or(0);
        loan_count += 1;

        // Get current timestamp
        let timestamp = env.ledger().timestamp();

        // Create loan request
        let loan = LoanRequest {
            loan_id: loan_count,
            borrower: borrower.clone(),
            amount,
            interest_rate,
            duration,
            is_funded: false,
            created_at: timestamp,
        };

        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.total_loans += 1;
        stats.active_loans += 1;

        // Store loan and update counters
        env.storage().instance().set(&LoanBook::Loan(loan_count), &loan);
        env.storage().instance().set(&LOAN_COUNT, &loan_count);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Loan request created with ID: {}", loan_count);
        
        loan_count
    }

    // Function 2: Fund a loan (lender accepts the loan request)
    pub fn fund_loan(env: Env, loan_id: u64, lender: Address) {
        // Verify the lender
        lender.require_auth();

        // Get loan details
        let mut loan = Self::get_loan_details(env.clone(), loan_id);

        // Validate loan can be funded
        if loan.loan_id == 0 {
            log!(&env, "Loan not found");
            panic!("Loan does not exist");
        }

        if loan.is_funded {
            log!(&env, "Loan already funded");
            panic!("Loan is already funded");
        }

        // Update loan status
        loan.is_funded = true;

        // Update platform statistics
        let mut stats = Self::get_platform_stats(env.clone());
        stats.funded_loans += 1;
        stats.active_loans -= 1;
        stats.total_volume += loan.amount;

        // Store updated loan and stats
        env.storage().instance().set(&LoanBook::Loan(loan_id), &loan);
        env.storage().instance().set(&STATS, &stats);
        
        env.storage().instance().extend_ttl(5000, 5000);

        log!(&env, "Loan ID: {} has been funded by lender", loan_id);
    }

    // Function 3: View loan details by ID
    pub fn get_loan_details(env: Env, loan_id: u64) -> LoanRequest {
        let key = LoanBook::Loan(loan_id);
        
        match env.storage().instance().get(&key) {
            Some(loan) => loan,
            None => panic!("Loan with ID {} not found", loan_id)
        }
    }

    // Function 4: Get platform statistics
    pub fn get_platform_stats(env: Env) -> PlatformStats {
        env.storage().instance().get(&STATS).unwrap_or(PlatformStats {
            total_loans: 0,
            active_loans: 0,
            funded_loans: 0,
            total_volume: 0,
        })
    }
}