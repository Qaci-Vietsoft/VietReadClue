import type { LucideIcon } from "lucide-react";
import type { Genre } from "../api";
import { BookOpen, Feather, Icon, MessagesSquare, Newspaper } from "./icons";

export const GENRE_ICON: Record<Genre, LucideIcon> = { tho: Feather, truyen: BookOpen, nghi_luan: MessagesSquare, thong_tin: Newspaper };

/** Biểu tượng của thể loại; tên thể loại luôn được ghi bằng chữ bên cạnh. */
export const GenreIcon = ({ genre, size = 22 }: { genre: Genre; size?: number }) => <Icon as={GENRE_ICON[genre] ?? BookOpen} size={size} />;

/** Ô màu có biểu tượng, màu lấy từ `data-genre` của phần tử ngoài. */
export const GenreTile = ({ genre }: { genre: Genre }) => <span className="tile-icon"><GenreIcon genre={genre} /></span>;
