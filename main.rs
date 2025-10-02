struct Student {
    name: String,
    major: String,

}
// Methods are added by IMPL statement

impl Student{
    fn new(s:String, s2:String) -> Student{ //static method
        Student {
            name: s,
            major: s2,
        }
    }

    fn set_major(&mut self, s:String){
        self.major = s;
    }
    fn get_major(&self) -> &String{
        &self.major
    }

}



fn main(){

    let mut my = Student::new("isaac".to_string(), "bussiness".to_string());
    println!("Getting major: {}",my.get_major());
    println!("Setting Major to cs");
    my.set_major("cs".to_string());
    println!("Getting major: {}",my.get_major());

}
