grimble: a TypeScript or JavaScript local that shares an import's name (`const fs = {}`) now shadows only its own scope, so `fs.writeFileSync` elsewhere in the file is still reported.
