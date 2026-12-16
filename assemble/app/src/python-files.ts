export type StarterModuleFile = {
  path: string;
  content: string;
};

export function pythonModuleName(path: string): string {
  return (
    path
      .split("/")
      .pop()
      ?.replace(/\.[^.]+$/, "") ?? path
  );
}

export function buildPythonModules(
  files: StarterModuleFile[],
  editedPath: string | null,
  editedCode: string,
): Record<string, string> {
  const modules: Record<string, string> = {};
  for (const file of files) {
    if (!file.path.endsWith(".py")) continue;
    modules[pythonModuleName(file.path)] = file.path === editedPath ? editedCode : file.content;
  }
  return modules;
}
