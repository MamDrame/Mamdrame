# Deux inscriptions, un seul compte

Dans Buy-01, un projet e-commerce en Java et Spring Boot, un test d’intégration soumet deux fois la même adresse et vérifie le nombre de comptes conservés dans MongoDB. Ce scénario séquentiel laisse une question ouverte. Que se passe-t-il si les deux demandes arrivent en même temps ?

## Choix de conception

Une vérification suivie d’une insertion laisse un intervalle pendant lequel une autre requête peut observer la même absence. Dans ce modèle en mémoire, chaque appel utilise le résultat d’une insertion atomique dans un ensemble concurrent. L’adresse sert de clé après suppression des espaces externes et passage en minuscules, une règle choisie pour cette démonstration.

Depuis la racine, avec un JDK 21 :

```sh
java inscription/Registration.java
```

Le premier contrôle rejoue une inscription avec une casse différente. Le second libère seize tâches sur une même clé et attend une seule acceptation. Les vérifications sont actives même sans option spéciale de la JVM.

## Limite

L’ensemble est partagé au sein d’une seule JVM. Pour plusieurs instances, je placerais la contrainte d’unicité dans le stockage partagé et vérifierais son existence effective. Je testerais aussi le traitement de l’erreur de doublon par l’API. La création du compte et la publication d’un événement Kafka constituent une autre question de cohérence, hors de cet exemple.
