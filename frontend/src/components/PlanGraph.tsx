import React, { useCallback, useMemo } from 'react';
import ReactFlow, {
  Node,
  Edge,
  Controls,
  Background,
  MiniMap,
  useNodesState,
  useEdgesState,
} from 'reactflow';
import { LogicalPlanNode, PhysicalPlanNode } from '@/types';
import { logicalPlanToFlow, physicalPlanToFlow, OPERATOR_COLORS } from '@/utils/planHelpers';
import 'reactflow/dist/style.css';

interface PlanGraphProps {
  plan?: LogicalPlanNode | PhysicalPlanNode;
  type: 'logical' | 'physical';
}

const CustomNode = ({ data }: { data: Record<string, unknown> }) => {
  const operator = data.operator as string;
  const color = OPERATOR_COLORS[operator] || '#6366f1';

  return (
    <div className="px-3 py-2 shadow-lg rounded-lg bg-slate-800 border-2 min-w-48">
      <div className="flex items-center gap-2">
        <div className="w-2 h-2 rounded-full" style={{ backgroundColor: color }} />
        <div className="font-mono text-sm font-medium text-slate-200">{data.label}</div>
      </div>
    </div>
  );
};

export const PlanGraph: React.FC<PlanGraphProps> = ({ plan, type }) => {
  const { nodes: initialNodes, edges: initialEdges } = useMemo(() => {
    if (!plan) return { nodes: [], edges: [] };
    return type === 'logical'
      ? logicalPlanToFlow(plan)
      : physicalPlanToFlow(plan);
  }, [plan, type]);

  const [nodes, setNodes, onNodesChange] = useNodesState<Node>(initialNodes);
  const [edges, setEdges, onEdgesChange] = useEdgesState<Edge>(initialEdges);

  const nodeTypes = useMemo(() => ({ default: CustomNode }), []);

  if (!plan) {
    return (
      <div className="flex items-center justify-center h-full text-slate-500">
        Aucun plan à afficher
      </div>
    );
  }

  return (
    <ReactFlow
      nodes={nodes}
      edges={edges}
      nodeTypes={nodeTypes}
      onNodesChange={onNodesChange}
      onEdgesChange={onEdgesChange}
      fitView
      className="bg-slate-900"
    >
      <Background color="#334155" />
      <MiniMap
        nodeColor={(node) => OPERATOR_COLORS[node.data?.operator as string] || '#6366f1'}
        maskColor="rgba(15, 23, 42, 0.7)"
      />
      <Controls />
    </ReactFlow>
  );
};