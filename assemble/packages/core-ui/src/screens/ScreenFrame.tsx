import type { ReactNode } from "react";

type NotBuiltScreenProps = {
  title: string;
};

export function ScreenFrame({
  title,
  children,
}: NotBuiltScreenProps & {
  children: ReactNode;
}) {
  const headingId = `${title.toLowerCase().replace(/\s+/g, "-")}-title`;
  return (
    <main className="screen" aria-labelledby={headingId}>
      <h2 id={headingId}>{title}</h2>
      {children}
    </main>
  );
}
