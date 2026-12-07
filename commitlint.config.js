export default {
  defaultIgnores: false,
  parserPreset: {
    parserOpts: {
      headerCorrespondence: ["subject"],
      headerPattern: /^([^\n]*)$/
    }
  },
  rules: {
    "header-max-length": [2, "always", 120],
    "subject-case": [2, "always", "sentence-case"],
    "subject-empty": [2, "never"],
    "subject-full-stop": [0],
    "type-empty": [0],
    "type-enum": [0]
  }
};
