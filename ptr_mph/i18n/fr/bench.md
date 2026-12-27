## Évaluation des performances

L'environnement d'évaluation est un Apple M2 Max, testé en conditions réelles avec le fichier de configuration `bench` (optimisation activée lors du lien complet) ; un échantillon de 200 000 clés a passé les vérifications complètes de bijectivité et de cohérence vectorielle/scalaire.

- Occupation mémoire : 2,662 bits/clé
- Temps de construction : 15,79 ms
- `index_hash` Requête ponctuelle : 4,91 ns/op
- `PtrMphRef::index_hash` Requête via vue sans copie : 4,05 ns/op
- `index_batch` Requête par lots vectorielle : 3,68 ns/op
- `index_batch` Requête par lots scalaire : 3,78 ns/op (accélération ×1,03)
