use chrono::{Datelike, Local, Timelike};
use cursive::{
    style::gradient::Linear, view::{Nameable, Resizable, ViewWrapper}, views::{Dialog, EditView, ListView, LinearLayout}, Cursive
};
// tabel: String::from(
//             "Avion, Pilot/Student, Instructor, Pornire Motor, Pornire Rulaj, Decolare, Aterizare, Oprire Motor\n",
//         );
fn main() {
    let mut siv = cursive::default();
    siv.set_user_data(     
        String::from(
            "Avion,Pilot/Student,Instructor,Pornire Motor,Pornire Rulaj,Decolare,Aterizare,Oprire Motor\n",
        )
    );
    fn add_in_tabel(s: &mut Cursive, data: &str) {
        s.with_user_data(|tabel: &mut String| tabel.push_str(format!("{},", data).as_str())).expect("test");
    }
    // let mut tabel = String::from(
    //     "Avion, Pilot/Student, Instructor, Pornire Motor, Pornire Rulaj, Decolare, Aterizare, Oprire Motor\n",
    // );
    // let mut data;
    let instructor = EditView::new()
        .on_submit_mut(|s: &mut Cursive, name: &str| {
            // tabel.push_str(name.clone());
            add_in_tabel(s, name);
            s.pop_layer();
        })
        .with_name("Instructor")
        .fixed_width(20);

    let student = EditView::new()
        .on_submit_mut(|s: &mut Cursive, name: &str| {
            // tabel.push_str(name.clone());
            add_in_tabel(s, name);
            s.pop_layer();
        })
        .with_name("Student")
        .fixed_width(20);

    let avionul = EditView::new()
        .on_submit_mut(|s: &mut Cursive, name: &str| {
            // tabel.push_str(name.clone());
            add_in_tabel(s, name);
            s.pop_layer();
        })
        .with_name("Avionul")
        .fixed_width(20);


    // let mut schimbare_tabel = |name: &str| {
    //     tabel.push_str(name);
    // };
    // let pilot_callback = |s: &mut Cursive, name: &str| {
    //     tabel.push_str(name);
    //     s.pop_layer();
    //     s.quit();

    //     // schimbare_tabel(name);
    // };
    // siv.add_layer(Dialog::new().title("Avionul").content(avionul).button(
    //     "Continue",
    //     |s: &mut Cursive| {
    //         s.pop_layer();
    //         data = siv.call_on_name("avionul", |view: &mut EditView| -> Arc<String> {
    //             // println!("test {:#?}", view.get_content());
    //             // siv.add_layer(Dialog::text(view.get_content()));
    //             // let string = view.get_content();
    //             // view.get_content()
    //         });
    //     },
    // ));
    //
    siv.add_layer(Dialog::new()
        .button("Oprire motor", move |s: &mut Cursive| {
            let now = Local::now();
            let str = format!("{}:{}", now.hour(), now.minute());
            add_in_tabel(s, str.as_str());
            s.pop_layer();
            s.quit();
        }).title("Oprire motor"));

    siv.add_layer(Dialog::new()
        .button("Aterizare", move |s: &mut Cursive| {
            let now = Local::now();
            let str = format!("{}:{}", now.hour(), now.minute());
            add_in_tabel(s, str.as_str());
            s.pop_layer();
        })
        .button("Touch and go", |s: &mut Cursive| {
            let now = Local::now();
            let str = format!("{}:{}", now.hour(), now.minute());
            add_in_tabel(s, str.as_str());
            add_in_tabel(s, ",\n,,,,");
            let str = format!("{}:{}", now.hour(), now.minute());
            add_in_tabel(s, str.as_str());
        })
        .title("Decolare"));
    
    
    siv.add_layer(Dialog::new()
        .button("Decolare", move |s: &mut Cursive| {
            let now = Local::now();
            let str = format!("{}:{}", now.hour(), now.minute());
            add_in_tabel(s, str.as_str());
            s.pop_layer();
        }).title("Decolare"));

    siv.add_layer(Dialog::new()
        .button("Pornire Rulaj", move |s: &mut Cursive| {
            let now = Local::now();
            let str = format!("{}:{}", now.hour(), now.minute());
            add_in_tabel(s, str.as_str());
            s.pop_layer();
        }).title("Pornire Rulaj"));

    siv.add_layer(Dialog::new()
        .button("Pornire Motor", move |s: &mut Cursive| {
            let now = Local::now();
            let str = format!("{}:{}", now.hour(), now.minute());
            add_in_tabel(s, str.as_str());
            s.pop_layer();
        }).title("Pornire Motor"));
     
    siv.add_layer(Dialog::around(instructor)
        .title("Instructor"));

    siv.add_layer(Dialog::around(student)
        .title("Student"));

    siv.add_layer(Dialog::around(avionul)
        .title("Avion"));
    siv.run();
    let test = siv.take_user_data::<String>().expect("bum");
    // tabel.push_str(data.unwrap().as_str());
    // println!("test {:#?}", data);
    println!("{}", test);
}
