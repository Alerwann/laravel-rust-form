use laravel::{ db::{self, col, values}, http::Redirect, inertia::{self, Page, props}, validation::Valid};

use crate::models::data_post::{DataPost};

pub async  fn index()->laravel::Result<Page> {
  let datas: Vec<DataPost>=db::table("data_post")
    .order_by(col("created_at").desc())
    .get()
    .await?;

    Ok(inertia::render("livreor", props! {datas=>datas}))
}
#[laravel::input(fills = DataPost)]
#[validate(anyone)]
pub struct  NewDataPost {
    #[validate(required, min_length(3))]
    pub pseudo:String,
    #[validate(required,min_value(0), max_value(20) )]
    pub  note :i16,
    #[validate(required, max_length(255), min_length(3))]
    pub commentaire:String
}
pub async fn store(Valid(data_input): Valid<NewDataPost>) -> laravel::Result<Redirect>{
    let pseudo =data_input.pseudo.trim().to_string() ;
    let  commentaire = data_input.commentaire.trim().to_string() ;
    let note=data_input.note;

    use std::collections::BTreeMap;

    let mut errors: BTreeMap<&'static str, &'static str> = BTreeMap::new();

        if pseudo.is_empty() {
            errors.insert("pseudo", "Le pseudo n'est pas valide");
        }

        if commentaire.is_empty() {
            errors.insert("commentaire", "Merci d'ajouter un commentaire");
        }

        if !errors.is_empty() {
        
            return Ok(Redirect::back().with("errors", errors));
        }
     

   db::table("data_post")
    .insert([values! 
         {pseudo: pseudo, note:note, commentaire:commentaire}
    ])
    .await?;

    Ok(Redirect::back())
    
}   