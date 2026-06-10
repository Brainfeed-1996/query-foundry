import React, { useState } from 'react';
import { Play, ChevronDown } from 'lucide-react';

interface SqlEditorProps {
  value: string;
  onChange: (value: string) => void;
  onRun: () => void;
}

const EXAMPLE_QUERIES = [
  { label: 'Scan simple avec filtre', value: 'SELECT * FROM users WHERE age > 30;' },
  { label: 'Agrégation GROUP BY', value: 'SELECT department, COUNT(*) FROM employees GROUP BY department;' },
  { label: 'Jointure interne', value: 'SELECT u.name, o.total FROM users u JOIN orders o ON u.id = o.user_id;' },
  { label: 'Top-N avec tri', value: 'SELECT * FROM products ORDER BY price DESC LIMIT 10;' },
  { label: 'Projection simple', value: 'SELECT name, email FROM users;' },
];

export const SqlEditor: React.FC<SqlEditorProps> = ({ value, onChange, onRun }) => {
  const [showExamples, setShowExamples] = useState(false);

  const handleSelectExample = (sql: string) => {
    onChange(sql);
    setShowExamples(false);
    onRun();
  };

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between px-3 py-2 border-b border-slate-700">
        <span className="text-sm font-medium text-slate-300">Éditeur SQL</span>
        <div className="relative">
          <button
            onClick={() => setShowExamples(!showExamples)}
            className="flex items-center gap-1 px-2 py-1 text-xs bg-slate-800 hover:bg-slate-700 rounded transition-colors"
          >
            Exemples <ChevronDown size={14} />
          </button>
          {showExamples && (
            <div className="absolute right-0 mt-1 w-64 bg-slate-800 border border-slate-600 rounded-lg shadow-lg z-10">
              {EXAMPLE_QUERIES.map((q, i) => (
                <button
                  key={i}
                  onClick={() => handleSelectExample(q.value)}
                  className="w-full text-left px-3 py-2 text-xs hover:bg-slate-700 transition-colors first:rounded-t-lg last:rounded-b-lg"
                >
                  {q.label}
                </button>
              ))}
            </div>
          )}
        </div>
      </div>

      <textarea
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder="Entrez votre requête SQL ici..."
        className="flex-1 w-full bg-slate-900 text-slate-200 font-mono text-sm p-3 resize-none outline-none placeholder:text-slate-500"
        spellCheck={false}
      />

      <div className="p-3 border-t border-slate-700">
        <button
          onClick={onRun}
          className="w-full flex items-center justify-center gap-2 bg-indigo-600 hover:bg-indigo-700 text-white font-medium py-2 rounded-lg transition-colors"
        >
          <Play size={16} />
          Exécuter la requête
        </button>
      </div>
    </div>
  );
};