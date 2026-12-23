import { useForm } from "@inertiajs/react";

interface DataPost {
    id: number;
    pseudo: string;
    commentaire: string;
    note: number;
    created_at: string;
    updated_at: string;
}

interface LivreOrProps {
    datas?: DataPost[];
    laravelVersion?: string;
}

export default function Livreor({ datas = [] }: LivreOrProps) {
    const { data, setData, post, processing, errors, reset } = useForm({
        pseudo: "",
        note: 10,
        commentaire: "",
    });

    const handleSubmit = (e: React.SubmitEvent<HTMLFormElement>) => {
        e.preventDefault();
        post("/api/livreor", {
            onSuccess: () => reset(),
        });
    };

    return (
        <div>
            <main className="my-8 mx-4">
                <section className="bg-stone-900 py-4 flex flex-col gap-2">
                    <h1 className="text-6xl text-center text-red-400">
                        Tableau des avis
                    </h1>
                    <p className="text-center italic font-semibold text-white text-2xl">
                        (Oui tous les avis sont vérifiés et justifiés !!!! 😂)
                    </p>
                </section>
                <ul className="grid grid-cols-1 lg:grid-cols-4 md:grid-cols-2 gap-4 m-2 ">
                    {datas.map((item) => (
                        <li
                            key={item.id}
                            className="px-2 py-4 border-2 bg-amber-100 rounded-2xl text-center "
                        >
                            <p className="text-3xl">
                                <strong>{item.pseudo}</strong> — {item.note}/20
                            </p>

                            <p className="text-2xl">{item.commentaire}</p>
                        </li>
                    ))}
                </ul>
                <section className="flex flex-col gap-2">
                    <h2 className="text-6xl text-center text-red-400 bg-stone-900 py-4 ">
                        Donne ton avis toi aussi !
                    </h2>
                    <form
                        onSubmit={handleSubmit}
                        className="grid-cols-1 grid gap-4 w-full items-center "
                    >
                        <div className="w-full justify-center flex flex-row items-center">
                            <label htmlFor="pseudo">Surnom</label>
                            <input
                                value={data.pseudo}
                                onChange={(e) =>
                                    setData("pseudo", e.target.value)
                                }
                                type="text"
                                id="pseudo"
                                className="ml-2 p-4 border-2 bg-amber-100 rounded-2xl"
                            />
                        </div>
                        <div className="w-full justify-center flex flex-row items-center">
                            <label htmlFor="note">Note</label>
                            <input
                                value={data.note ?? 0}
                                onChange={(e) =>
                                    setData("note", Number(e.target.value))
                                }
                                type="number"
                                min={0}
                                max={20}
                                id="note"
                                className="ml-2 p-4 border-2 bg-amber-100 rounded-2xl"
                            />
                        </div>
                        <div className="flex flex-row items-center w-full justify-center">
                            <label htmlFor="commentaire">Commentaire</label>

                            <textarea
                                value={data.commentaire}
                                onChange={(e) =>
                                    setData("commentaire", e.target.value)
                                }
                                maxLength={255}
                                id="commentaire"
                                className="ml-2 p-4 border-2 bg-amber-100 rounded-2xl"
                            />
                        </div>
                        <button
                            type="submit"
                            className="p-4 bg-green-200 border-2 rounded-2xl md:mx-50 "
                            disabled={processing}
                        >
                            Envoyer le commentaire
                        </button>
                    </form>
                </section>
            </main>
        </div>
    );
}
