use crate::game::{Color, Field};

const RAINBOW_FIELD: &'static str = "gggyyyyGbbbOyyyogYgYyoorBbooggBgrgggGrrryyoggbrrgoObbggyyoRbroooorbbooorrrrrBbRrrryYoRbbbOyybbbbryyyggGoo";
const RED_FIELD: &'static str = "gGooOrrrYbbbbbrrooygGbyyyGooOrBbbRggByrrrogoobbrrrggOoRyggggbrrbbbobboyyyyBoyggboogbooYRryyyYgyyygggorrry";
const BLUE_FIELD: &'static str = "rrggyyYggrrrrooOrrBbGyggRgYroobOobgggroggggGybbooogrrooooBbygbbrrrbBbbObyyGggYyrbbyyybboybyyyyRoooRyyborr";
const GREEN_FIELD: &'static str = "OgbbrrrgggYyyrrggggrygRggryyrybboGyyGbrrrrooybooooggbbbboRoobROrboooBYoorYOrrrrbbbyyyoBgggyyyyGByyooggbbb";

pub fn rainbow_field() -> [[Field; 7]; 15] {
    field(RAINBOW_FIELD)
}

pub fn red_field() -> [[Field; 7]; 15] {
    field(RED_FIELD)
}

pub fn blue_field() -> [[Field; 7]; 15] {
    field(BLUE_FIELD)
}

pub fn green_field() -> [[Field; 7]; 15] {
    field(GREEN_FIELD)
}

fn field(string: &str) -> [[Field; 7]; 15] {
    let mut chars_iter = string.chars();
    let mut field: [[Field; 7]; 15] = [[Field {
        color: Color::Rainbow,
        star: false,
        marked: false,
        reachable: false,
    }; 7]; 15];
    for y in 0..7 {
        for x in 0..15 {
            if let Some(c) = chars_iter.next() {
                let color;
                let star;
                match c {
                    'g' => {
                        color = Color::Green;
                        star = false
                    }
                    'G' => {
                        color = Color::Green;
                        star = true;
                    }
                    'y' => {
                        color = Color::Yellow;
                        star = false;
                    }
                    'Y' => {
                        color = Color::Yellow;
                        star = true;
                    }
                    'b' => {
                        color = Color::Blue;
                        star = false;
                    }
                    'B' => {
                        color = Color::Blue;
                        star = true;
                    }
                    'r' => {
                        color = Color::Red;
                        star = false;
                    }
                    'R' => {
                        color = Color::Red;
                        star = true;
                    }
                    'o' => {
                        color = Color::Orange;
                        star = false;
                    }
                    'O' => {
                        color = Color::Orange;
                        star = true;
                    }
                    _ => panic!("invalid string for field"),
                }
                field[x][y] = Field::new(color, star)
            }
        }
    }
    field
}
