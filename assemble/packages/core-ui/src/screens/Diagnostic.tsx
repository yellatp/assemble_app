import { ScreenFrame } from "./ScreenFrame";

export type DiagnosticOptionView = {
  id: string;
  text: string;
};

export type DiagnosticQuestionView = {
  id: string;
  prompt: string;
  competency: string;
  options: DiagnosticOptionView[];
  answer: string | null;
};

export type DiagnosticViewData = {
  specializationId: string;
  questions: DiagnosticQuestionView[];
};

export type DiagnosticProps = {
  view: DiagnosticViewData | null;
  status: string;
  error: string | null;
  onAnswer: (questionId: string, optionId: string) => void;
  onContinue: () => void;
};

export function DiagnosticScreen({ view, status, error, onAnswer, onContinue }: DiagnosticProps) {
  return (
    <ScreenFrame title="Diagnostic">
      <p className="diagnostic-status" role="status">
        {status}
      </p>
      {error ? (
        <p className="app-error diagnostic-error" role="alert">
          {error}
        </p>
      ) : null}
      {view ? (
        <div className="diagnostic-form">
          {view.questions.map((question, index) => (
            <fieldset className="diagnostic-question" key={question.id}>
              <legend>
                {index + 1}. {question.prompt}
              </legend>
              <p>Competency: {question.competency}</p>
              {question.options.map((option) => (
                <label data-option-id={option.id} key={option.id}>
                  <input
                    checked={question.answer === option.id}
                    name={question.id}
                    onChange={() => onAnswer(question.id, option.id)}
                    type="radio"
                    value={option.id}
                  />
                  {option.text}
                </label>
              ))}
            </fieldset>
          ))}
          <button
            aria-label="Continue to mission board"
            disabled={view.questions.some((question) => question.answer === null)}
            onClick={onContinue}
            type="button"
          >
            Continue to mission board
          </button>
        </div>
      ) : (
        <p>No diagnostic is available.</p>
      )}
    </ScreenFrame>
  );
}
