## Évaluation des performances

L'environnement d'évaluation est un Apple M2 Max, utilisant le fichier de configuration `bench` (optimisation lors du lien complet), mesuré en conditions réelles ; tous les chemins passent avec une empreinte de validation déterministe identique.

- Octets du sample d'origine : 427563 B, octets après encodage : 137305 B (ratio de compression de 3,11)
- Temps de construction `build` : 33,29 ns/entrée
- Temps de recherche ponctuelle `get` : 556,38 ns/op
- Temps de localisation `seek` : 678,30 ns/op
- Temps de parcours séquentiel `iter` : 35,10 ns/entrée
- Chemin vectoriel `common_prefix_len` : 21,62 ns/op
- Chemin scalaire `common_prefix_len` : 151,20 ns/op (accélération de 6,99×)
