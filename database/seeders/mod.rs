
use laravel::model::create;
use laravel::db::{self, values,seeder};
use crate::models::User;

#[seeder( without_events)]
pub async fn database() -> laravel::Result<()> {
    // User::factory().count(10).create().await?;

    create!(User::factory() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    Ok(())
}


#[seeder(default,without_events)]
pub  async fn data_post()->laravel::Result<()> {
   db::table("data_post")
        .insert([
            values! { pseudo: "Alice", commentaire: "Très bon accueil, rien à redire.", note: 20_i16 },
            values! { pseudo: "Marc", commentaire: "Interface claire et rapide.", note: 18_i16 },
            values! { pseudo: "Chloé", commentaire: "Bon contenu, quelques détails à peaufiner.", note: 15_i16 },
            values! { pseudo: "Lucas", commentaire: "Réponse utile et bien structurée.", note: 17_i16 },
            values! { pseudo: "Emma", commentaire: "Note minimale pour tester la borne basse.", note: 0_i16 },
            values! { pseudo: "Hugo", commentaire: "Expérience correcte dans l'ensemble.", note: 13_i16 },
            values! { pseudo: "Léa", commentaire: "Navigation fluide sur mobile et desktop.", note: 19_i16 },
            values! { pseudo: "Nathan", commentaire: "Temps de chargement un peu long hier.", note: 9_i16 },
            values! { pseudo: "Sarah", commentaire: "Explications simples à suivre.", note: 16_i16 },
            values! { pseudo: "Tom", commentaire: "Rien de particulier, ça fait le job.", note: 11_i16 },
            values! { pseudo: "Camille", commentaire: "Bonne prise en main dès la première visite.", note: 14_i16 },
            values! { pseudo: "Julien", commentaire: "Quelques bugs mineurs déjà signalés.", note: 7_i16 },
            values! { pseudo: "Inès", commentaire: "Très satisfaite du résultat final.", note: 20_i16 },
            values! { pseudo: " Enzo", commentaire: "Espace de test pour vérifier le trim.", note: 10_i16 },
            values! { pseudo: "Zoé", commentaire: "Dernière entrée du jeu de seed.", note: 12_i16 },
        ])
        .await?;
    Ok(())
}