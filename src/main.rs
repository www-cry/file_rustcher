/*
Source code of File_Rustcher
the main idea behind this program is utilizing the additions of the rust itself
called rust_search and sysinfo
sysinfo is used to collect the drives, for now it's proved to work in windows
not sure about mac or linux, most likely could work but would require adding additional
safe-guard for checking the used OS
rust_search in itself is the main tool utilized
it has really many uses and it's rly customizable
for example u can set the exact name but it's very strict about upper/lowercase and it wasn't rly implemented yet in this snippet

Below in the code there is a block that explains the way that the program is supposed to process

in case you want to modify:
main_menu is pointless to touch because it exists solely for keeping the menu alive while making it look less ugly

function_handlers

is the function operation unit:
for things like exact_name you would have to add to the SearchParameters a String value

then in the select_file_and_type

you can add a simple while loop
Example of such:
let mut buf: String = String::new();
let dont_stop_loop: bool = true;
while (dont_stop_loop)
{
io::stdin().readline(mut& buf);
let choice: u8 = buf.trim().parse();
println("You know the right name?\n 1.Yes\n2.No");
match choice
{
1=> {your handler, u can just ask ai to make it for you},
2=> dont_stop_loop = false;
_=> acts as default, you can handle it however you like, if u wish it to just skip the step paste {},
}
}
then in the search_runner
you would have to change the way it handles the name and put something like
if self.exact_name.is_empty()
    if self.filename.is_empty()
or smt similar
*/


mod main_menu;
mod function_handler;
use std::io::{self};
use::std::process;
use main_menu::MenuStates;
use function_handler::SearchParameters;
use sysinfo::Users;
fn main() {
    /* Надо ебануть сюда несколько вещей:
    1. Придумать как будет обслуживаться меню (из быстрых вариантов использовать енум для след. типов: Поиск, Меню, Ошибка, выход)(Сделано)
    2. Создать функции для поиска с продумыванием как именно можно представить поиск для разных ситуаций (Не сделано ещё)
    Примеры следующие: Пользователь знает название файла но не знает диска где он может находится и примерного пути или типа файла(Уже в процессе)
    */
    let mut menu_staff = MenuStates::default();
    let mut search_staff = SearchParameters::default();
    // init function was ignored because it's just 3 vars
    menu_staff.keep_menu_alive = true;
    menu_staff.first_menu_called = false;
    search_staff.max_found = Some(5);
    let mut start_menu_string: &str = "FILE RUSTCHER\n\n\n\n not the best name for a file searcher, huh?\n\n\n\nYour options:\n1. Start searching\n2. Exit\n";
    let menu_string: &str = "1. Start searching\n2. Exit\n";
    // menu loop
    while menu_staff.keep_menu_alive == true
    {
        if menu_staff.first_menu_called == false
        {
            if let Ok(user) = Users::new_with_refreshed_list()
            {
                println!("______________________________________\n");
                for x in &user
                {
                    println!("Welcome {:?}", x.name());
                }
                println!("______________________________________\n");
            }
            menu_staff.first_menu_called = true;
        }
        else if menu_staff.first_menu_called == true {
            start_menu_string = menu_string;
        }
        print!("{start_menu_string}");
        let mut input_str: String = String::new();
        io::stdin().read_line(&mut input_str).expect("Failed to get answer");
        let input_parsed: u8 = input_str.trim().parse().expect("Failed to convert answer to a valid number");
        match input_parsed
        {
            /*
            1) List the drives
            2) Get the filename, max_count and filetype
            3) Get the path to the file
            4) Print the vector with the time-elapsed
            */
            1=> {
                search_staff.collect_the_drives();
                search_staff.select_file_and_type();
                let f_name:&str = &search_staff.filename.to_string();
                println!("______________________________________\n");
                println!("Searcher filename: {}", f_name);
                println!("______________________________________\n\n\n");

                println!("Selected max_count is {}", search_staff.max_found.expect("Error in main with selected max_count"));
                search_staff.menu_get_file_path();
                if search_staff.known_path_to_file.is_some()
                {
                    println!("known_path_to_file is fine :)\n");
                }
                // the search function
                search_staff.search_runner();
            },
            2=>{
                println!("______________________________________\n");
                println!("Bye!");
                println!("______________________________________"); menu_staff.keep_menu_alive = false},
            _=>println!("the numba is either too big or 2 small :c\n"),
        }
    }
    process::exit(1);
}