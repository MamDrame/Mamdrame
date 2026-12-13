# Choisir une vague de tâches en Go

Dans Stock Exchange Sim, des tâches doivent partager des ressources limitées. Cet exemple isole le choix des tâches qui peuvent commencer ensemble. Toutes les dépendances doivent avoir été terminées avant cette vague.

Avec trois unités disponibles, l’extraction en réserve deux. La vérification doit attendre la fin de l’extraction. L’archivage coûte deux unités et ne tient plus dans le budget. La journalisation, qui coûte une unité, peut démarrer.

Depuis la racine, avec Go 1.21 ou ultérieur :

```sh
go test -v ordonnancement/plan.go ordonnancement/plan_test.go
```

Les tests vérifient la première vague, le passage à la suivante, un budget nul, une capacité négative et la présence de deux tâches de même identifiant.

## Compromis

L’ordre d’entrée rend le résultat prévisible. Il peut conduire à une utilisation sous-optimale des ressources. Avec un budget de quatre et des coûts de trois, deux et deux, choisir la première tâche laisse une unité libre. Choisir les deux dernières utiliserait les quatre unités. Une politique de sélection optimale dépendrait de l’objectif poursuivi.

La fonction suppose un graphe de dépendances validé en amont. Elle ne détecte pas les cycles.
