grimble: a C# local named like a type (`var File`) now shadows only its own scope, so `File.WriteAllText` in another method is still reported.
