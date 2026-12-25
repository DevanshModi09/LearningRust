struct Credentials {
    username: String,
    password: String,
}
enum Status {
    Connected,
    Interrupted,
}

fn connect_to_database() -> Status {
    return Status::Connected;
}
fn login(creds: Credentials) {}
fn logout(creds: Credentials){
    //Logout the users
}
fn get_user(creds: Credentials) {}
fn authenticate(creds: Credentials) {
    if let Status::Connected = connect_to_database() {
        login(creds);
    }
}





