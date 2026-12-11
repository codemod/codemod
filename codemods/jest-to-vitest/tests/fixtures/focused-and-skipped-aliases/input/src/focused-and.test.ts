fdescribe("focused suite", () => {
  fit("runs alone", () => {});
  xit("is skipped", () => {});
});

xdescribe("skipped suite", () => {
  xtest("is skipped", () => {});
});
