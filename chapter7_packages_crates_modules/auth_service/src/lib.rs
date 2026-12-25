mod auth_utils {
    pub fn login(creds: self::models::Credentials) {
        crate::database::get_user(creds)
    }
    fn logout(creds: self::models::Credentials) {
        //Logout the user
    }
    pub mod models {
        pub struct Credentials {
            username: String,
            password: String,
        }
    }
}
use auth_utils::models::Credentials;
use database::connect_to_database;
pub fn authenticate(creds: Credentials) {
    if let database::Status::Connected = connect_to_database() {
        auth_utils::login(creds);
    }
}

mod database {
    use crate::auth_utils::models::Credentials;
    pub enum Status {
        Connected,
        Interrupted,
    }
    pub fn connect_to_database() -> Status {
        return Status::Connected;
    }
    pub fn get_user(creds: Credentials) {
        //Get user from the databse
    }
}
