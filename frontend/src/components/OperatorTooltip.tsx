import React from 'react';
import { LogicalPlanNode, PhysicalPlanNode } from '@/types';

interface OperatorTooltipProps {
  node: LogicalPlanNode | PhysicalPlanNode;
  visible: boolean;
  x: number;
  y: number;
}

export const OperatorTooltip: React.FC<OperatorTooltipProps> = ({ node, visible, x, y }) => {
  if (!visible) return null;

  const isLogical = 'estimatedCost' in node;

  return (
    <div
      className="absolute bg-slate-800 border border-slate-600 rounded-lg p-3 shadow-xl z-50 min-w-64"
      style={{ left: x + 10, top: y + 10 }}
    >
      <div className="text-sm font-semibold text-indigo-400 mb-2">{node.operator}</div>
      {isLogical ? (
        <>
          {'estimatedCost' in node && (
            <div className="text-slate-300 text-xs">
              <span className="text-slate-500">Coût estimé:</span> {node.estimatedCost?.toLocaleString() ?? 'N/A'}
            </div>
          )}
          {'estimatedRows' in node && (
            <div className="text-slate-300 text-xs mt-1">
              <span className="text-slate-500">Lignes estimées:</span> {node.estimatedRows?.toLocaleString() ?? 'N/A'}
            </div>
          )}
        </>
      ) : (
        <>
          {'actualTimeMs' in node && (
            <div className="text-slate-300 text-xs">
              <span className="text-slate-500">Temps (ms):</span> {node.actualTimeMs?.toFixed(2) ?? 'N/A'}
            </div>
          )}
          {'actualRows' in node && (
            <div className="text-slate-300 text-xs mt-1">
              <span className="text-slate-500">Lignes traitées:</span> {node.actualRows?.toLocaleString() ?? 'N/A'}
            </div>
          )}
          {'actualLoops' in node && (
            <div className="text-slate-300 text-xs mt-1">
              <span className="text-slate-500">Boucles:</span> {node.actualLoops ?? 'N/A'}
            </div>
          )}
        </>
      )}
    </div>
  );
};