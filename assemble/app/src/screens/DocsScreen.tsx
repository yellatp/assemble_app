import { PROMISE, TAGLINE } from "./LearnerSetupScreens";

const SECTIONS = [
  {
    id: "getting-started",
    title: "Getting started",
    body: "Choose a target — the role, level and sectors you are working toward. Assemble downloads only that path, then runs offline.",
  },
  {
    id: "missions",
    title: "How missions work",
    body: "Each mission walks through investigate, decide, build, defend and reflect. You keep your evidence, and your hints stay gated until you need them.",
  },
  {
    id: "ai-assistant",
    title: "AI Assistant",
    body: "Bring your own model. Your key is stored only in your OS keychain, and the assistant follows your active role and sector guidance.",
  },
  {
    id: "progress",
    title: "Progress and evidence",
    body: "Finished missions become evidence in your Progress page. Export it when you want to take your record elsewhere.",
  },
  {
    id: "diagnostics",
    title: "Diagnostics",
    body: "Settings → Diagnostics checks your environment and indexes the documents installed with your packs.",
  },
  {
    id: "source",
    title: "Source",
    body: "Assemble is open source. Read the code, follow the roadmap and report issues on GitHub.",
    href: "https://github.com/yellatp/assemble_app",
  },
];

export function DocsScreen() {
  return (
    <section className="screen" aria-label="Docs">
      <h1>Docs</h1>
      <p className="promise">
        {TAGLINE} — {PROMISE}
      </p>
      <div className="docs-list">
        {SECTIONS.map((section) => (
          <article className="docs-card" key={section.id}>
            <h2>{section.title}</h2>
            <p>{section.body}</p>
            {"href" in section && section.href ? (
              <a href={section.href} rel="noreferrer" target="_blank">
                Open the repository ↗
              </a>
            ) : null}
          </article>
        ))}
      </div>
    </section>
  );
}
