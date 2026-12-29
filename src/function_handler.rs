
use std::io::{self};
use sysinfo::Disks;
use rust_search::{SearchBuilder};
use std::time::{SystemTime};
//use sysinfo::ProcessesToUpdate::Some;

#[derive(Default)]
pub struct SearchParameters
{
    /*  To put it as blindly as possible:
    In a struct we store the SearchParameters, but the issue is some of the parameters must be either a value or Nothing, and how to put that Nothing I don't know yet cuz nullptr didn't work, None as well...*/ 
    pub collected_drives: Vec<Option<String>>,
    pub filename: String,
    pub selected_drive: Option<String>,
    pub selected_type_of_file: Option<String>,
    pub known_path_to_file: Option<String>,
    pub result: Vec<String>,
    pub max_found: Option<u64>,
}


impl SearchParameters
{
    // getting printing and pushing to a vector the list of the drives of pc
    pub fn collect_the_drives(&mut self) {
        if let Ok(disks) = Disks::new_with_refreshed_list(){
            println!("The list of the found drives:\n");
        for x in &disks
        {
        println!("{:?}: {:?}", x.name(), x.mount_point());
        let name_in_str: Option<&str> = x.mount_point().to_str();
        let parsed_str: Option<String> = name_in_str.map(str::to_string);
        self.collected_drives.push(parsed_str);
        }
        }
        let mut buf: String = String::new();
        println!("______________________________________\n");
        println!("Do you happen to know the exact drive where it could be?\n1.Yes\n2.No");
        println!("______________________________________\n");
        io::stdin().read_line(&mut buf).expect("Error input In collect_the_drives\n");
        let choice: u8 = buf.trim().parse().expect("Failed to convert the input in collect_the_drives\n");
        buf.clear();
        match choice
        {
            1=> {
                println!("______________________________________\n");
                println!("Then type the drive please :)\nThe example is: d, D");
                println!("______________________________________\n");
        io::stdin().read_line(&mut buf).expect("Failed to get input for drive selection\n");
        let requested_drive = buf.trim().to_uppercase();
        let edited_drive_for_comprassion = format!(r"{}:\", requested_drive);
if let Some(Some(drive)) = self.collected_drives.iter().find(
    |drive| drive.as_deref() == Some(&edited_drive_for_comprassion)
) {
    self.selected_drive = Some(drive.clone());
    println!("______________________________________\n");
    println!("Selected drive is: {}\n", drive);
    println!("______________________________________\n\n\n");
}
},
2=> {},
_=> println!("WRONG INPUT\n"),
        }
    }
    pub fn select_file_and_type(&mut self)
    {
        let mut buf: String = String::new();
        println!("______________________________________\n");
        println!("Enter the file name\n");
        println!("______________________________________\n\n\n");
        if io::stdin().read_line(&mut buf).is_ok()
        {
            self.filename = buf.trim().to_string();
        }
        println!("\n______________________________________\n");
        println!("What's ur max number of expected result?\n");
        println!("______________________________________\n\n");
        let max_number: u64;
        let mut buf: String = String::new();
        if io::stdin().read_line(&mut buf).is_ok()
        {
            max_number = buf.trim().parse().expect("\nFailed to convert max_number");
            self.max_found = Some(max_number);
        }
        println!("______________________________________\n");
        println!("Do you happen to know the exact type of the file?\n1.Yes\n2.No");
        println!("______________________________________\n\n");
        let mut buf = String::new();
        io::stdin().read_line(&mut buf).expect("Failed to get the answer in select_file_and_type");
        let choice:u8 = buf.trim().parse().expect("Failed to get argument for menu in select_file_and_type");
        match choice
        {
            1=>{
                buf.clear();
                println!("Enter the type: ");
                if io::stdin().read_line(&mut buf).is_ok()
        {
            let redacted_buf: String = buf.trim().to_lowercase();
            if !redacted_buf.is_empty()
            {
                self.selected_type_of_file = Some(redacted_buf);
            }
            else {
                self.selected_type_of_file = None;
            }
        }
            },
            2=> {},
            _=> println!("Wrong input in select_file_and_type menu in selected_type_of_file\n"),
        }
        
    }
    pub fn get_file_path_helper(raw: &str) -> Option<String>
    {
        let cleaned_path = raw.trim().trim_matches(|c| c == '"' || c == '\'');
        if cleaned_path.is_empty()
        {
            println!("\nError in getting the path, parse it as in example pls...\n");
            return None;
        }

        let user_path = std::path::Path::new(cleaned_path);
        if !user_path.exists()
        {
            println!("\nUser path doesn't exist...\n");
            return None;
        }
        if !user_path.is_dir()
        {
            println!("\nWrong directory selected\n");
            return None;
        }
        return Some(cleaned_path.to_string());
    }
    pub fn menu_get_file_path(&mut self)
    {
        let x: u8;
        let mut buf:String = String::new();
        let mut filepath_buf:String = String::new();
        let filepath_parsed: String;
        println!("______________________________________\n");
        println!("Do you know the path where your file could be?\n 1. Yes\n 2. No");
        println!("______________________________________\n\n");
        io::stdin().read_line(&mut buf).expect("\nFailed to get your answer in menu_get_file_path");
        x = buf.trim().parse().expect("\nFailed to convert your answer in menu_get_file_path");
        match x{
            1 => {
                println!("______________________________________\n");
                println!("\nEnter the path then here's the example: D:\\Beach\n");
                println!("______________________________________\n\n\n"); 
        if io::stdin().read_line(&mut filepath_buf).is_ok()
    {
        filepath_parsed = filepath_buf.to_string();
        self.known_path_to_file = SearchParameters::get_file_path_helper(&filepath_parsed);
    }},
            2 => println!("No worries\n"),
            _ => println!("Error in input for filepath!\n"),
        }
        
    }

    pub fn search_runner(&mut self)
    {
        println!("______________________________________\n");
        println!("\n[Search] Extracting the settings... \n");
        println!("______________________________________\n\n");
        let mut b = SearchBuilder::default();
        let new_location = self.known_path_to_file.as_deref()
        .map(str::trim).filter(|s| !s.is_empty())
        .or_else(||{
            self.selected_drive
            .as_deref().map(str::trim).filter(|s| !s.is_empty())
        });
        // handling the path
        if let Some(loc) = new_location
        {
            b = b.location(loc);
        }
        // Handling extensions (like cfg, bin etc)
        if let Some(ext) = self.selected_type_of_file.as_deref()
        {
            let cleaned = ext.trim().trim_start_matches('.').to_lowercase();
            if !cleaned.is_empty()
            {
                b = b.ext(cleaned);
            }
        }
        // Handling exact limit
        if let Some(max) = self.max_found.filter(|&n| n > 0)
        {
            b = b.limit(max as usize);
        }
        // Handling the filename
        if !self.filename.is_empty()
        {
            b = b.name_contains(self.filename.clone());
        }
        println!("______________________________________\n");
        println!("\n[Search] Starting the search...");
        println!("______________________________________\n\n");
        let dur = SystemTime::now();
        self.result = b.build().collect();
        let total_time_spent_looking_for_file = dur.elapsed();
        if !self.result.is_empty()
        {
            println!("______________________________________\n");
            println!("Found {} matches\nThe amount of time spent: {:?}", self.result.len(), total_time_spent_looking_for_file);
            println!("\nHere's the list:\n");

            for i in self.result.iter()
            {
                println!("{}\n", i);
            }
            println!("______________________________________\n");
        }
        else {
            println!("\nSadly, I failed to find anything :c \n");
        }        
    }
}
