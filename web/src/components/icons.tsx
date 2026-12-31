/**
 * Bộ biểu tượng dùng chung (Lucide, nét mảnh): vẽ giống nhau trên mọi hệ điều
 * hành và theo màu chữ của giao diện sáng/tối. Biểu tượng đứng cạnh chữ chỉ để trang trí nên ẩn
 * khỏi trình đọc màn hình; nút chỉ có biểu tượng phải tự mang `aria-label`.
 */
import type { LucideIcon } from "lucide-react";

export {
  ArrowLeft,
  ArrowRight,
  BookOpen,
  BookOpenCheck,
  ChartColumn,
  Check,
  Copy,
  Download,
  Plus,
  Printer,
  ChevronDown,
  ChevronLeft,
  ChevronRight,
  ChevronUp,
  Circle,
  CircleCheck,
  CircleDashed,
  ClipboardCheck,
  Eraser,
  House,
  Info,
  SlidersHorizontal,
  ClockAlert,
  ExternalLink,
  Feather,
  FileText,
  Flame,
  Gauge,
  MessagesSquare,
  Mic,
  Newspaper,
  Pause,
  Play,
  Volume2,
  VolumeX,
  FileStack,
  Lightbulb,
  Search,
  SendHorizontal,
  Square,
  GraduationCap,
  Highlighter,
  LogOut,
  Moon,
  MessageCircle,
  MonitorSmartphone,
  PanelLeftClose,
  PanelLeftOpen,
  RefreshCw,
  RotateCcw,
  Route,
  Sparkles,
  Sun,
  Timer,
  Users,
  X,
} from "lucide-react";

/** Biểu tượng trang trí cạnh chữ: kích thước chuẩn 16px, ẩn khỏi cây trợ năng. */
export function Icon({ as: Glyph, size = 16, className }: { as: LucideIcon; size?: number; className?: string }) {
  return <Glyph size={size} strokeWidth={1.75} aria-hidden="true" focusable="false" className={className} />;
}
