import { useEffect } from "react";
import { useNavigate } from "react-router-dom";
import {
  Layout,
  PageHeader,
  PageContent,
  EmptyState,
  PageLoading,
} from "@/components/layout";
import { useProjectStore, formatDuration, formatFileSize } from "@/services/project-store";

export default function HomePage() {
  const navigate = useNavigate();
  const { projects, projectsLoading, loadProjects, deleteProject } =
    useProjectStore();

  useEffect(() => {
    loadProjects();
  }, [loadProjects]);

  return (
    <Layout>
      <div className="flex flex-col h-full">
        <PageHeader
          title="项目列表"
          actions={
            <button
              onClick={() => navigate("/setup")}
              className="flex items-center gap-2 rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90"
            >
              <svg
                className="w-4 h-4"
                fill="none"
                stroke="currentColor"
                viewBox="0 0 24 24"
              >
                <path
                  strokeLinecap="round"
                  strokeLinejoin="round"
                  strokeWidth={2}
                  d="M12 4v16m8-8H4"
                />
              </svg>
              新建录制
            </button>
          }
        />

        <PageContent className="flex-1 overflow-auto">
          {projectsLoading ? (
            <PageLoading />
          ) : projects.length === 0 ? (
            <EmptyState
              icon={
                <svg
                  className="w-16 h-16"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={1.5}
                    d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z"
                  />
                </svg>
              }
              title="暂无录制项目"
              description="点击上方按钮开始您的第一次录制"
              action={
                <button
                  onClick={() => navigate("/setup")}
                  className="rounded-lg bg-primary px-4 py-2 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90"
                >
                  开始录制
                </button>
              }
            />
          ) : (
            <div className="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
              {projects.map((project) => (
                <ProjectCard
                  key={project.project_id}
                  project={project}
                  onClick={() => navigate(`/editor/${project.project_id}`)}
                  onDelete={() => deleteProject(project.project_id)}
                />
              ))}
            </div>
          )}
        </PageContent>
      </div>
    </Layout>
  );
}

interface ProjectCardProps {
  project: {
    project_id: string;
    created_at: string;
    updated_at: string;
    duration_ns: number;
    window_title: string;
    app_name: string;
    thumbnail: string | null;
    has_exports: boolean;
    disk_size_bytes: number;
  };
  onClick: () => void;
  onDelete: () => void;
}

function ProjectCard({ project, onClick, onDelete }: ProjectCardProps) {
  const createdDate = new Date(project.created_at).toLocaleDateString("zh-CN", {
    month: "short",
    day: "numeric",
    hour: "2-digit",
    minute: "2-digit",
  });

  return (
    <div
      className="group relative rounded-lg border border-border bg-card overflow-hidden transition-shadow hover:shadow-md cursor-pointer"
      onClick={onClick}
    >
      {/* Thumbnail */}
      <div className="aspect-video bg-muted flex items-center justify-center">
        {project.thumbnail ? (
          <img
            src={`data:image/png;base64,${project.thumbnail}`}
            alt={project.window_title}
            className="w-full h-full object-cover"
          />
        ) : (
          <svg
            className="w-12 h-12 text-muted-foreground"
            fill="none"
            stroke="currentColor"
            viewBox="0 0 24 24"
          >
            <path
              strokeLinecap="round"
              strokeLinejoin="round"
              strokeWidth={1.5}
              d="M15 10l4.553-2.276A1 1 0 0121 8.618v6.764a1 1 0 01-1.447.894L15 14M5 18h8a2 2 0 002-2V8a2 2 0 00-2-2H5a2 2 0 00-2 2v8a2 2 0 002 2z"
            />
          </svg>
        )}
      </div>

      {/* Duration badge */}
      <div className="absolute top-2 right-2 rounded bg-black/60 px-2 py-0.5 text-xs text-white">
        {formatDuration(project.duration_ns)}
      </div>

      {/* Info */}
      <div className="p-4">
        <h3 className="font-medium truncate" title={project.window_title}>
          {project.window_title}
        </h3>
        <p className="text-sm text-muted-foreground truncate">
          {project.app_name}
        </p>
        <div className="mt-2 flex items-center justify-between text-xs text-muted-foreground">
          <span>{createdDate}</span>
          <span>{formatFileSize(project.disk_size_bytes)}</span>
        </div>
      </div>

      {/* Delete button */}
      <button
        onClick={(e) => {
          e.stopPropagation();
          onDelete();
        }}
        className="absolute top-2 left-2 opacity-0 group-hover:opacity-100 rounded bg-red-500/80 p-1.5 text-white transition-opacity hover:bg-red-500"
        title="删除项目"
      >
        <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path
            strokeLinecap="round"
            strokeLinejoin="round"
            strokeWidth={2}
            d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16"
          />
        </svg>
      </button>

      {/* Export badge */}
      {project.has_exports && (
        <div className="absolute bottom-16 right-2">
          <span className="rounded bg-green-500/20 px-2 py-0.5 text-xs text-green-600">
            已导出
          </span>
        </div>
      )}
    </div>
  );
}
