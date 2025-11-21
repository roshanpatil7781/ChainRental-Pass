#![no_std]

use soroban_sdk::{contract, contractimpl, contracttype, Env, Address, String};

#[contracttype]
#[derive(Clone)]
pub struct Car {
    pub owner: Address,
    pub name: String,
    pub rent_price_per_hour: u64,
    pub deposit_amount: u64,
    pub is_available: bool,
}

#[contracttype]
#[derive(Clone)]
pub struct Rental {
    pub renter: Address,
    pub car_owner: Address,
    pub car_name: String,
    pub rent_start: u64,
    pub rent_end: u64,
    pub deposit_paid: u64,
    pub total_rent_cost: u64,
    pub is_active: bool,
    pub is_deposit_refunded: bool,
}

#[contracttype]
pub enum CarKey {
    ByName(String),
}

#[contracttype]
pub enum RentalKey {
    ById(u64),
}

#[contract]
pub struct ChainRentCar;

#[contractimpl]
impl ChainRentCar {
    // Register a new car
    pub fn register_car(env: Env, name: String, rent_price_per_hour: u64, deposit_amount: u64) {
        let owner = env.current_contract_address(); // FIX

        let store = env.storage().persistent();

        let key = CarKey::ByName(name.clone());

        if store.has(&key) {
            panic!("Car with this name already registered");
        }

        let car = Car {
            owner,
            name,
            rent_price_per_hour,
            deposit_amount,
            is_available: true,
        };

        store.set(&key, &car);
    }

    // Start a rental
    pub fn start_rental(env: Env, car_name: String, rent_duration_hours: u64) -> u64 {
        let renter = env.current_contract_address(); // FIX

        let store = env.storage().persistent();

        let car_key = CarKey::ByName(car_name.clone());

        let mut car: Car = store
            .get(&car_key)
            .unwrap_or_else(|| panic!("Car not found"));

        if !car.is_available {
            panic!("Car is not available");
        }

        let now = env.ledger().timestamp();
        let rent_end = now + rent_duration_hours * 3600;

        let deposit = car.deposit_amount;
        let rent_cost = rent_duration_hours * car.rent_price_per_hour;

        car.is_available = false;
        store.set(&car_key, &car);

        let rental = Rental {
            renter,
            car_owner: car.owner.clone(),
            car_name,
            rent_start: now,
            rent_end,
            deposit_paid: deposit,
            total_rent_cost: rent_cost,
            is_active: true,
            is_deposit_refunded: false,
        };

        // Rental ID counter
        let count_key = String::from_str(&env, "rental_count");
        let mut rental_count: u64 = store.get(&count_key).unwrap_or(0);
        rental_count += 1;
        store.set(&count_key, &rental_count);

        store.set(&RentalKey::ById(rental_count), &rental);

        rental_count
    }

    // End a rental
    pub fn end_rental(env: Env, rental_id: u64) {
        let store = env.storage().persistent();

        let mut rental: Rental = store
            .get(&RentalKey::ById(rental_id))
            .unwrap_or_else(|| panic!("Rental not found"));

        if !rental.is_active {
            panic!("Rental already ended");
        }

        let now = env.ledger().timestamp();

        let elapsed_time = if now > rental.rent_start {
            now - rental.rent_start
        } else {
            0
        };

        let elapsed_hours = (elapsed_time + 3599) / 3600;

        let car_key = CarKey::ByName(rental.car_name.clone());
        let mut car: Car = store.get(&car_key).unwrap();

        let _final_cost = elapsed_hours * car.rent_price_per_hour;

        rental.is_active = false;
        rental.is_deposit_refunded = true;

        store.set(&RentalKey::ById(rental_id), &rental);

        car.is_available = true;
        store.set(&car_key, &car);
    }

    // Get rental
    pub fn get_rental(env: Env, rental_id: u64) -> Rental {
        env.storage()
            .persistent()
            .get(&RentalKey::ById(rental_id))
            .unwrap_or_else(|| panic!("Rental not found"))
    }

    // Get car
    pub fn get_car(env: Env, car_name: String) -> Car {
        env.storage()
            .persistent()
            .get(&CarKey::ByName(car_name))
            .unwrap_or_else(|| panic!("Car not found"))
    }
}
