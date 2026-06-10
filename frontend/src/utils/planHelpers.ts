import { LogicalPlanNode, PhysicalPlanNode } from './types';
import { Node, Edge } from 'reactflow';

// Couleurs par type d'opérateur
export const OPERATOR_COLORS: Record<string, string> = {
  Scan: '#6366f1',
  Filter: '#f59e0b',
  Project: '#10b981',
  Aggregate: '#8b5cf6',
  Sort: '#ec4899',
  Limit: '#06b6d4',
  Join: '#f97316',
  SeqScan: '#6366f1',
  HashAggregate: '#8b5cf6',
  SortMerge: '#ec4899',
  HashJoin: '#f97316',
};

// Convertit un plan logique en nœuds React Flow
export function logicalPlanToFlow(
  node: LogicalPlanNode,
  parentId?: string,
  index: number = 0
): { nodes: Node[]; edges: Edge[] } {
  const nodes: Node[] = [];
  const edges: Edge[] = [];
  const nodeId = node.id || `node-${index}`;

  nodes.push({
    id: nodeId,
    type: 'default',
    position: { x: 0, y: index * 150 },
    data: {
      label: getNodeLabel(node),
      operator: node.operator,
      estimatedCost: node.estimatedCost,
      estimatedRows: node.estimatedRows,
    },
    style: {
      backgroundColor: '#1e293b',
      borderColor: OPERATOR_COLORS[node.operator] || '#6366f1',
      borderWidth: 2,
      color: '#e2e8f0',
    },
  });

  if (parentId) {
    edges.push({
      id: `edge-${parentId}-${nodeId}`,
      source: parentId,
      target: nodeId,
      animated: true,
    });
  }

  if (node.children) {
    let childIndex = 0;
    for (const child of node.children) {
      const childResult = logicalPlanToFlow(child, nodeId, childIndex);
      nodes.push(...childResult.nodes);
      edges.push(...childResult.edges);
      childIndex++;
    }
  }

  return { nodes, edges };
}

// Convertit un plan physique en nœuds React Flow
export function physicalPlanToFlow(
  node: PhysicalPlanNode,
  parentId?: string,
  index: number = 0
): { nodes: Node[]; edges: Edge[] } {
  const nodes: Node[] = [];
  const edges: Edge[] = [];
  const nodeId = node.id || `node-${index}`;

  nodes.push({
    id: nodeId,
    type: 'default',
    position: { x: 0, y: index * 150 },
    data: {
      label: getNodeLabel(node),
      operator: node.operator,
      actualTimeMs: node.actualTimeMs,
      actualRows: node.actualRows,
    },
    style: {
      backgroundColor: '#1e293b',
      borderColor: OPERATOR_COLORS[node.operator] || '#6366f1',
      borderWidth: 2,
      color: '#e2e8f0',
    },
  });

  if (parentId) {
    edges.push({
      id: `edge-${parentId}-${nodeId}`,
      source: parentId,
      target: nodeId,
      animated: true,
    });
  }

  if (node.children) {
    let childIndex = 0;
    for (const child of node.children) {
      const childResult = physicalPlanToFlow(child, nodeId, childIndex);
      nodes.push(...childResult.nodes);
      edges.push(...childResult.edges);
      childIndex++;
    }
  }

  return { nodes, edges };
}

function getNodeLabel(node: LogicalPlanNode | PhysicalPlanNode): string {
  switch (node.operator) {
    case 'Scan':
      return `Scan: ${node.table || 'table'}`;
    case 'SeqScan':
      return `SeqScan: ${node.table || 'table'}`;
    case 'Filter':
      return `Filter: ${node.condition || 'condition'}`;
    case 'Project':
      return `Project: ${node.expressions?.join(', ') || ''}`;
    case 'Aggregate':
    case 'HashAggregate':
      return `Aggregate: ${node.groupBy?.join(', ') || 'group by'}`;
    case 'Sort':
    case 'SortMerge':
      return `Sort: ${node.orderBy?.join(', ') || 'order by'}`;
    case 'Limit':
      return `Limit: ${node.limit ?? ''}`;
    case 'Join':
    case 'HashJoin':
      return `${node.joinType || 'Join'}: ${node.condition || ''}`;
    default:
      return node.operator;
  }
}