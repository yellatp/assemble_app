import { useEffect, useState } from "react";
import { ALL_ENTRIES } from "./captions";

export function QuoteFooter() {
  const [index, setIndex] = useState(0);
  const [visible, setVisible] = useState(true);

  useEffect(() => {
    const interval = window.setInterval(() => {
      setVisible(false);
      window.setTimeout(() => {
        setIndex((value) => {
          const next = Math.floor(Math.random() * ALL_ENTRIES.length);
          return next === value ? (next + 1) % ALL_ENTRIES.length : next;
        });
        setVisible(true);
      }, 240);
    }, 7000);
    return () => window.clearInterval(interval);
  }, []);

  const entry = ALL_ENTRIES[index % ALL_ENTRIES.length];

  return (
    <footer className="quote-footer" aria-label="Assemble quote">
      <span className="quote-footer__label">Assemble says</span>
      <span className={`quote-footer__text${visible ? " is-visible" : ""}`}>
        {entry?.caption ?? ""}
      </span>
    </footer>
  );
}
