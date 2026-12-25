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
