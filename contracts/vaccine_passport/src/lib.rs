#![no_std]
use soroban_sdk::{contract, contractimpl, contracttype, Address, Env, String};

#[contract]
pub struct VaccinePassport;

#[contractimpl]
impl VaccinePassport {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
    }

    /// Admin function to add or update a vaccination record for a user.
    /// Each address can only have one record (can be updated).
    pub fn vaccinate(env: Env, admin: Address, user: Address, vaccine_name: String, dose_number: u32, date: u64) {
        admin.require_auth();

        let record = VaccinationRecord {
            vaccine_name,
            dose_number,
            date,
        };

        env.storage().instance().set(&user, &record);
    }

    /// User function to verify their own vaccination record.
    pub fn get_record(env: Env, user: Address) -> Option<VaccinationRecord> {
        user.require_auth();
        env.storage().instance().get(&user)
    }
}

#[derive(Debug, Clone, Eq, PartialEq)]
#[contracttype]
pub struct VaccinationRecord {
    pub vaccine_name: String,
    pub dose_number: u32,
    pub date: u64,
}