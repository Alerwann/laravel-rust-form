import { Head, Link } from "@inertiajs/react";

export default function Welcome() {
    return (
        <>
            <Head title="Essaie" />
            <div>
                <header className="bg-stone-900 py-4 ">
                    <h1 className="text-6xl text-center text-red-400">
                        Premier site en laravel Rust
                    </h1>
                </header>
                <main className="p-10  bg-amber-50 flex flex-col gap-4">
                    <p className="text-2xl">
                        Voici ce que j'ai retenu du peux d'expérience en 1
                        journée :
                    </p>
                    <ul className="ml-8 flex flex-col gap-2">
                        <li>Le front est basé sur REACT et Tailwind</li>
                        <li>Le back est en RUST</li>
                        <li>La Gestion des routes est simple</li>
                        <li>
                            Dans l'organisation des dossier le front et le back
                            ne sont pas séparé aussi proprement que dans un
                            projet REACT JS par exemple
                        </li>
                        <li>
                            La documentation est claire et facile à comprendre
                        </li>
                    </ul>
                    <p>
                        En le testant j'ai eu l'impression de mélanger du JAVA,
                        du python , du dart. Le package de base est configuré
                        avec les fichier md de beaucoup d'ia.{" "}
                    </p>
                    <span>
                        Pour tester le fonctionnement d'un formulaire avec un
                        ajout en base de donné,{" "}
                        <Link
                            href="/livreor"
                            className="underline underline-offset-2 decoration-blue-600 text-blue-600"
                        >
                            cliquez ici
                        </Link>
                    </span>
                </main>
            </div>
        </>
    );
}
