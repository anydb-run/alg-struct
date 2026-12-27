## Évaluation des performances

L'environnement de test est un Apple M2 Max ; les mesures ont été effectuées avec le profil de configuration `bench` (optimisation activée lors du lien complet), et tous les chemins de calcul ont été validés par une empreinte de cohérence des résultats déterministes.

- Occupation mémoire : 6,48 bits/entrée (réduction d'environ 9,88× par rapport à un entier brut de 64 bits)
- Encodage vectoriel `from_sorted` : 2,41 ns/élément
- Encodage scalaire `from_sorted` : 2,41 ns/élément
- Lecture aléatoire ponctuelle `get` : 17,73 ns/op
- Lecture par lots `get_batch` : 20,00 ns/op
- Recherche du successeur `next_geq` : 50,11 ns/op
- Itération séquentielle `iter` : 1,51 ns/élément
