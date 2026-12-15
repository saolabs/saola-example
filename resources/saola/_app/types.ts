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
