frob check is faster: it runs grimble graph once instead of once each for PM037 and PM038, and COV001 finds the calls that poison every test's reach in one graph walk instead of one walk per test.
