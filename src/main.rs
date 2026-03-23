/*
By: <Seren Greig>
Date: 2026-03-10
Program Details: <A program to calculate the cost and change of purchases at Bob's store.>
*/

mod modules;
use crate::modules::grid::draw_grid;
use crate::modules::label::Label;
use crate::modules::label::TextAlign;
use crate::modules::preload_image::TextureManager;
use crate::modules::still_image::StillImage;
use crate::modules::text_button::TextButton;
use crate::modules::text_input::TextInput;
use crate::modules::scale::use_virtual_resolution;

use macroquad::prelude::*;

/// Set up window settings before the app runs
fn window_conf() -> Conf {
    Conf {
        window_title: "bobs-store".to_string(),
        window_width: 1500,
        window_height: 1150,
        fullscreen: false,
        high_dpi: true,
        window_resizable: true,
        sample_count: 4, // MSAA: makes shapes look smoother
        ..Default::default()
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let btn_exit = TextButton::new(1425.0, 25.0, 50.0, 50.0, "x", RED, GRAY, 40);
   
    let texture_manager = TextureManager::new();
    texture_manager
        .preload_with_loading_screen(
            &[
                "assets/monster.png",
                "assets/gummies.png",
                "assets/popcorn.png",
                "assets/oreos.png",
                "assets/fresca.png",
            ],
            None,
        )
        .await;
    let font = load_ttf_font("assets/quack.ttf").await.unwrap();

    let mut txt_1 = TextInput::new(720.0, 125.0, 150.0, 80.0, 25.0);
    let mut txt_2 = TextInput::new(720.0, 325.0, 150.0, 80.0, 25.0);
    let mut txt_3 = TextInput::new(720.0, 525.0, 150.0, 80.0, 25.0);
    let mut txt_4 = TextInput::new(720.0, 725.0, 150.0, 80.0, 25.0);
    let mut txt_5 = TextInput::new(720.0, 925.0, 150.0, 80.0, 25.0);

    let img_gummies = StillImage::new("assets/gummies.png", 200.0, 200.0, 50.0, 50.0, true, 1.0).await;
    let mut lbl_gummies = Label::new("Sweet Shop Blue\nWhale Gummies - $3.25", 300.0, 150.0, 20);
    lbl_gummies.with_font(font.clone());

    let img_popcorn = StillImage::new("assets/popcorn.png", 200.0, 200.0, 50.0, 270.0, true, 1.0).await;
    let mut lbl_popcorn = Label::new("Cineplex Big Screen\nButter Popcorn - $4.25", 300.0, 350.0, 20);
    lbl_popcorn.with_font(font.clone());

    let img_oreos = StillImage::new("assets/oreos.png", 250.0, 250.0, 35.0, 450.0, true, 1.0).await;
    let mut lbl_oreos = Label::new("Oreo Double Stuffed\nCookies - $3.75", 300.0, 550.0, 20);
    lbl_oreos.with_font(font.clone());

    let img_fresca = StillImage::new("assets/fresca.png", 140.0, 200.0, 90.0, 680.0, true, 1.0).await;
    let mut lbl_fresca = Label::new("Fresca Single Canned\nPop - $1.50", 300.0, 750.0, 20);
    lbl_fresca.with_font(font.clone());

    let img_monster = StillImage::new("assets/monster.png", 120.0, 180.0, 100.0, 910.0, true, 1.0).await;
    let mut lbl_monster = Label::new("Monster Energy Zero\nUltra - $3.75", 300.0, 950.0, 20);
    lbl_monster.with_font(font.clone());

    let mut lbl_out = Label::new("", 950.0, 150.0, 50);
    lbl_out.with_fixed_size(510.0, 700.0).with_border(BLACK, 5.0);
    lbl_out.with_alignment(TextAlign::Center);
    lbl_out.with_font(font.clone());

    let mut txt_cash = TextInput::new(950.0, 820.0, 500.0, 80.0, 25.0);
    txt_cash.set_prompt("Please enter cash amount given");

    let mut btn_calc = TextButton::new(950.0, 950.0, 500.0, 100.0, "Calculate", BLUE, DARKBLUE, 40);
    btn_calc.with_font(font.clone());

    loop {
        clear_background(WHITE);
      use_virtual_resolution(1500.0, 1150.0);
       
        if btn_exit.click() {
            break;
        }

        let gummies = txt_1.get_text().parse::<f32>();
        let popcorn = txt_2.get_text().parse::<f32>();
        let oreos = txt_3.get_text().parse::<f32>();
        let fresca = txt_4.get_text().parse::<f32>();
        let monster = txt_5.get_text().parse::<f32>();

        if btn_calc.click() {
            if let (Ok(gummies), Ok(popcorn), Ok(oreos), Ok(fresca), Ok(monster)) = (gummies, popcorn, oreos, fresca, monster) {
                let amount =
                    (gummies as f64 * 3.25) + (popcorn as f64 * 4.25) + (oreos as f64 * 3.75) + (fresca as f64 * 1.50) + (monster as f64 * 3.75);
                let cash = txt_cash.get_text().parse::<f64>().unwrap();
                let change = cash - amount;
                if cash < amount {
                    lbl_out.set_text(&format!("Not enough money has been given to complete this transaction."));
                }

                lbl_out.set_text(&format!("The total of your purchase is ${:.2} and the change is ${:.2}", amount, change));
            } else {
                lbl_out.set_text("ERROR: Invalid input. Please ensure all text\nfields are filled out with numbers 0 or above.");
            }
        }
        draw_grid(50.0, BROWN);
        img_monster.draw();
        img_gummies.draw();
        img_popcorn.draw();
        img_oreos.draw();
        img_fresca.draw();

        lbl_gummies.draw();
        lbl_popcorn.draw();
        lbl_oreos.draw();
        lbl_fresca.draw();
        lbl_monster.draw();
        lbl_out.draw();

        txt_1.draw();
        txt_2.draw();
        txt_3.draw();
        txt_4.draw();
        txt_5.draw();
        txt_cash.draw();
        next_frame().await;
    }
}
