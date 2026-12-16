export type MascotMood =
  | "strategist"
  | "coffee"
  | "silly"
  | "fighter"
  | "daydreamer"
  | "genius"
  | "frustrated"
  | "celebration"
  | "sleepy"
  | "curious";

export type CaptionEntry = {
  mood: MascotMood;
  caption: string;
};

export const CAPTIONS: Record<MascotMood, readonly string[]> = {
  curious: [
    "Wait… what happens if I change just one parameter?",
    "I have 99 questions and a dataset for all of them.",
    "Curiosity is my favorite debugging tool.",
    "I don't stop at 'it works.' I need to know why.",
    "Another rabbit hole? Don't mind if I do.",
    "Learning something new just unlocked another 47 questions.",
    "Exploring the unknown, one line of code at a time.",
    "The documentation has answers. I have more questions.",
    "Not confused. Just exploring multiple possibilities.",
    "Building at the speed of curiosity.",
    "Came for one tutorial. Left with an entire new career path.",
    "Started with Python. Somehow ended up exploring neural networks.",
    "My syllabus says basics. My curiosity says transformers.",
    "I understand the concept. Now let me try explaining it to my laptop.",
    "I don't know everything. That's literally why I'm here.",
    "From 'What is Python?' to 'Let's build an AI agent.'",
    "Your curiosity is the only prerequisite. Everything else is learnable.",
    "Come with questions. Leave with projects.",
    "Curiosity > Comfort.",
    "Too curious to quit.",
    "Learning is my superpower.",
  ],
  genius: [
    "I don't predict the future. I train models to get suspiciously close.",
    "My neurons have neurons. It's called deep learning.",
    "I see patterns where others see chaos.",
    "My favorite kind of magic? A well-trained model.",
    "Model loading… genius pending.",
    "Brain.exe is running.",
    "Warning: Ideas compiling.",
  ],
  strategist: [
    "Trust the process. Validate the model.",
    "Less guessing. More gradient descent.",
    "Data in. Intelligence out. Hopefully.",
    "If the model fails, we call it an experiment.",
    "Currently teaching machines how to think. Still working on myself.",
    "I describe the idea. AI helps me build the madness.",
    "Prompt. Build. Break. Debug. Repeat.",
    "Automating the boring stuff to make room for the interesting stuff.",
    "I don't have bugs. I have unexpected learning opportunities.",
    "Somewhere between the error message and enlightenment.",
    "Innovation starts with an unreasonable question.",
    "Today's confusion is tomorrow's breakthrough.",
    "Think. Code. Repeat.",
    "Powered by prompts.",
    "Trust the dataset.",
    "Making AI make sense.",
    "Certified problem overthinker.",
    "I don't need to know everything. I just need to know how to figure it out.",
    "Don't just learn the algorithm. Become the person who knows when to use it.",
    "You don't have to be a genius to build something intelligent.",
  ],
  coffee: [
    "Turning caffeine into neural networks.",
    "Just me, my model, and a questionable amount of training data.",
    "Keep calm and compile.",
  ],
  silly: [
    "It's not broken. It's an undocumented feature.",
    "I fixed one bug and accidentally discovered three more.",
    "Vibe coding? More like vibe debugging.",
    "Overfitting? No, my model is just emotionally attached to the training data.",
    "Pair programming with AI. Arguing with AI is a bonus.",
    "My AI assistant knows too much about my unfinished projects.",
    "I brought the idea. The AI brought the code. The bugs brought themselves.",
    "I said 'quick prototype.' Three hours later, it's a platform.",
    "AI wrote the code. I asked it to explain the code. Now we're both confused.",
    "The code is innocent until proven guilty.",
    "Stack Overflow is my unofficial co-founder.",
    "My next project might be a little too ambitious. Again.",
  ],
  fighter: [
    "I came. I saw. I optimized the hyperparameters.",
    "Small experiments. Ridiculously big ambitions.",
    "Why settle for using technology when you can create it?",
    "Building things that yesterday I thought were impossible.",
    "Ideas are cheap. Prototypes are exciting.",
    "Turning 'someone should build this' into 'I built this.'",
    "Learning by building. Growing by breaking things.",
    "I don't need a perfect plan. I need a working prototype.",
    "One notebook, 27 experiments, zero regrets.",
    "I may be a beginner, but my ideas are already in production.",
    "The learning curve is steep. So am I. Eventually.",
    "Born to build.",
    "Build first. Panic later.",
    "Currently in build mode.",
    "From zero coding experience to building things I once thought were impossible.",
    "The best way to understand AI? Stop watching. Start building.",
    "Less tutorial-hopping. More project-shipping.",
  ],
  daydreamer: [
    "What if we pushed this idea a little further?",
    "Dream in ideas. Think in algorithms. Build in code.",
    "One prompt away from another ambitious side project.",
    "Human creativity. Machine acceleration. Endless possibilities.",
    "Today's curiosity is tomorrow's innovation.",
    "I don't wait for the future. I experiment with it.",
    "One crazy idea. A thousand lines of possibility.",
    "Future loading…",
    "I asked AI to build my idea. Now I have 17 new ideas.",
    "Warning: Ideas compiling.",
  ],
  frustrated: [
    "The bug was hiding. I was hunting.",
    "One semicolon away from greatness.",
    "Debugging: because computers enjoy keeping secrets.",
    "Error 404: My patience not found.",
    "It worked five minutes ago. I swear.",
    "The compiler said no. I said let's negotiate.",
    "Plot twist: The bug was me.",
    "My coding partner never sleeps. Unfortunately, neither do my bugs.",
    "Every expert was once confused by a missing semicolon.",
    "Debugging my destiny.",
  ],
  sleepy: [
    "Training my model to be smarter than my sleep schedule.",
    "Behind every intelligent model is someone debugging at 2 AM.",
    "Currently downloading knowledge… 2% complete.",
    "Learning never stops. Neither does my browser tab count.",
  ],
  celebration: [
    "Ship it. Then improve it.",
    "From 'what if?' to 'look what I built!'",
    "Ideas in production.",
    "Let's experiment!",
  ],
};

// Every line, flattened with its mood — the full dynamic pool for the Home greeting.
export const ALL_ENTRIES: readonly CaptionEntry[] = (Object.keys(CAPTIONS) as MascotMood[]).flatMap(
  (mood) => CAPTIONS[mood].map((caption) => ({ mood, caption })),
);

export const STEP_MOOD: Record<string, MascotMood> = {
  brief: "curious",
  investigate: "genius",
  decide: "strategist",
  build: "fighter",
  verify: "frustrated",
  defend: "strategist",
  reflect: "daydreamer",
};

export const LOADING_CAPTION = "Model loading… genius pending.";

export function captionFor(mood: MascotMood, index = 0): string {
  const pool = CAPTIONS[mood];
  return pool[index % pool.length] ?? "";
}
