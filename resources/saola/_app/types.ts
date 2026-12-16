/** Một việc cần làm, đúng hình dạng JSON của `Todo` trong src/modules/todos/service.rs. */
export interface Todo {
    id: number;
    title: string;
    done: boolean;
    priority: 'low' | 'normal' | 'high';
    due_label: string;
    overdue: boolean;
}

/** Lỗi từ App.API / HttpService: lỗi kiểm tra nằm ở `errors` hoặc `response.data.errors`. */
export interface ApiError {
    message?: string;
    errors?: Record<string, unknown>;
    response?: {data?: {errors?: Record<string, unknown>}};
}

/** Một tin nhắn trong màn thử Lam Sơn mini (chỉ ở client). */
export interface ChatMessage {
    id: number;
    role: string;
    text: string;
}

/** Một cuộc trò chuyện ở cột lịch sử của Lam Sơn mini. */
export interface Conversation {
    id: number;
    title: string;
    preview: string;
}

/** Một cuốn sách trong màn thử «Kệ Sách» (chỉ ở client). */
export interface Book {
    id: number;
    title: string;
    author: string;
    color: string;
    rating: string;
    count: string;
}

/** Sách đã có trong thư viện: tiến độ đọc và cờ mới thêm. */
export interface OwnedBook {
    id: number;
    title: string;
    author: string;
    color: string;
    progress: number;
    fresh: boolean;
}
