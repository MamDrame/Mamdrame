# Un trajet, plusieurs départs

Dans Transit Engine, les données temps réel peuvent viser une seule course d’un service à fréquence. Une annulation appliquée au seul identifiant de trajet risque de supprimer des départs encore valables.

La clé de cet exemple réunit le trajet, la date de service et l’heure de départ initiale. Une clé inconnue ou ambiguë laisse le tableau intact. Les heures sont exprimées en minutes après minuit.

| Départ | Arrivée | Mise à jour |
|---|---|---|
| 08 h 00 | 08 h 45 | Maintenu |
| 08 h 10 | 08 h 30 | Annulé |
| 08 h 16 | 08 h 36 | Maintenu |

Un voyageur présent à 07 h 59 peut attendre le départ de 08 h 16 et arriver neuf minutes avant le premier bus. Le second test compare les deux courses maintenues et vérifie aussi le cas où aucun départ n’est accessible.

Depuis la racine, avec Rust stable :

```sh
rustc --edition 2021 --test transit/departures.rs -o /tmp/transit-tests
/tmp/transit-tests
```

## Limite

La recherche compare uniquement des trajets directs sur une journée. L’exemple ne traite ni les correspondances ni le calcul complet de Transit Engine avec RAPTOR. Il permet de tester la sélection d’une course indépendamment du moteur.
