mod auth_utils;
mod database;

use auth_utils::models::Credentials;
use database::connect_to_database;
pub fn authenticate(creds: Credentials) {
    if let database::Status::Connected = connect_to_database() {
        auth_utils::login(creds);
    }
}
