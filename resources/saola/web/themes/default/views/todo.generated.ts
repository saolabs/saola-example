import { View, ViewController, app, Application } from '@saolabs/client';
import type { ViewConfigThis } from '@saolabs/client';


const __VIEW_PATH__ = 'web.todo';
const __VIEW_NAMESPACE__ = 'web.';
const __VIEW_TYPE__ = 'view';
const __VIEW_CONFIG__ = {
    hasSuperView: false,
    viewType: 'view',
    sections: {},
    wrapperConfig: { enable: false, tag: null, subscribe: true, attributes: {} },
    hasAwaitData: true,
    hasFetchData: false,
    usesVars: true,
    hasSections: false,
    hasSectionPreload: false,
    hasPrerender: true,
    renderLongSections: [],
    renderSections: [],
    prerenderSections: []
};

/**
 * Props của view — sinh tự động từ @props/@vars, không sửa tay.
 * Optional hết vì khai báo nào cũng có default.
 */
export interface ViewProps {
    todos?: any[];
    total?: number;
    completed?: number;
    /** viewId server gán khi hydrate */
    __SSR_VIEW_ID__?: string;
    [key: string]: any;
}


class ViewViewController extends ViewController {
    constructor(view: View) {
        super(view, __VIEW_PATH__, __VIEW_TYPE__);
        if (typeof (this as any).setStaticConfig === 'function') {
            (this as any).setStaticConfig(__VIEW_CONFIG__);
        } else {
            (this as any).config = __VIEW_CONFIG__;
        }
    }
}

class ViewView extends View {
    constructor(__data__: any = {}, systemData: any = {}) {
        super(__VIEW_PATH__, __VIEW_TYPE__, ViewViewController);
        const App: Application = app("App") as Application;
        const $view: ViewView = this;
        const $app: Application = App;
        const $controller: ViewViewController = this.__ctrl__;
        const __STATE__ = this.__ctrl__.states;
        const {__base__, __layout__, __page__, __component__, __template__, __module__, __context__, __partial__, __system__, __env = {}, __helper = {}, __site = {}} = systemData;
        const __VIEW_ID__ = __data__.__SSR_VIEW_ID__ || App.View.generateViewId();

        const useState = (value: any) => {
            return __STATE__.__useState(value);
        };
        const updateRealState = (state: any) => {
            __STATE__.__.updateRealState(state);
        };

        const lockUpdateRealState = () => {
            __STATE__.__.lockUpdateRealState();
        };
        const updateStateByKey = (key: string, state: any) => {
            __STATE__.__.updateStateByKey(key, state);
        };


        const __UPDATE_DATA_TRAIT__: any = {};
        let {todos = [], total = 0, completed = 0}: { todos?: any[]; total?: number; completed?: number } = __data__;
        __STATE__.__.register('todos', todos);
        __STATE__.__.register('total', total);
        __STATE__.__.register('completed', completed);
        const set$items = __STATE__.__.register('items');
        let items: any[] = todos;
        const setItems = (state: any[]) => {
            items = state;
            set$items(state);
        };
        __STATE__.__.setters.setItems = setItems;
        __STATE__.__.setters.items = setItems;
        const update$items = (value: any[]) => {
            if(__STATE__.__.canUpdateStateByKey){
                updateStateByKey('items', value);
                items = value;
            }
        };
        const set$count = __STATE__.__.register('count');
        let count: number = total;
        const setCount = (state: number) => {
            count = state;
            set$count(state);
        };
        __STATE__.__.setters.setCount = setCount;
        __STATE__.__.setters.count = setCount;
        const update$count = (value: number) => {
            if(__STATE__.__.canUpdateStateByKey){
                updateStateByKey('count', value);
                count = value;
            }
        };
        const set$done = __STATE__.__.register('done');
        let done: number = completed;
        const setDone = (state: number) => {
            done = state;
            set$done(state);
        };
        __STATE__.__.setters.setDone = setDone;
        __STATE__.__.setters.done = setDone;
        const update$done = (value: number) => {
            if(__STATE__.__.canUpdateStateByKey){
                updateStateByKey('done', value);
                done = value;
            }
        };
        const set$error = __STATE__.__.register('error');
        let error: string = '';
        const setError = (state: string) => {
            error = state;
            set$error(state);
        };
        __STATE__.__.setters.setError = setError;
        __STATE__.__.setters.error = setError;
        const update$error = (value: string) => {
            if(__STATE__.__.canUpdateStateByKey){
                updateStateByKey('error', value);
                error = value;
            }
        };
        const set$busy = __STATE__.__.register('busy');
        let busy: boolean = false;
        const setBusy = (state: boolean) => {
            busy = state;
            set$busy(state);
        };
        __STATE__.__.setters.setBusy = setBusy;
        __STATE__.__.setters.busy = setBusy;
        const update$busy = (value: boolean) => {
            if(__STATE__.__.canUpdateStateByKey){
                updateStateByKey('busy', value);
                busy = value;
            }
        };
        __UPDATE_DATA_TRAIT__.todos = (__next: any) => { todos = __next; updateStateByKey('todos', __next); };
        __UPDATE_DATA_TRAIT__.total = (__next: any) => { total = __next; updateStateByKey('total', __next); };
        __UPDATE_DATA_TRAIT__.completed = (__next: any) => { completed = __next; updateStateByKey('completed', __next); };
        const __VARIABLE_LIST__: any = ["todos", "total", "completed"];


        let stream: EventSource | undefined;

            function show(next: any[]) {
                setItems(next);
                setCount(next.length);
                setDone(next.filter((t: any) => t.done).length);
            }

            // Đồng bộ: server gửi lại cả danh sách mỗi khi có thay đổi (từ trang này, app iOS/Android hay nơi khác).
            function mounted() {
                stream = new EventSource(App.Router.href('api.todos.stream'));
                stream.addEventListener('update', (event) => show(JSON.parse((event as MessageEvent).data)));
            }
            function unmounted() {
                stream?.close();
            }

            async function change(method: string, route: string, params?: object, payload?: object): Promise<boolean> {
                if (busy) return false;
                setBusy(true);
                setError('');
                try {
                    // URL luôn qua href(tên route): bản dist ra URL đầy đủ theo apiUrl, bản SSR ra đường dẫn của server.
                    const http = App.API.getHttpService();
                    await http.request(method, App.Router.href(route, params ?? {}), payload ?? null);
                    // Ghi xong thì tải lại danh sách và cập nhật dữ liệu view tại chỗ, không tải lại trang.
                    const next = (await http.get(App.Router.href('api.todos.index'))).data;
                    show(next);
                    setBusy(false);
                    return true;
                } catch {
                    setError('Không thể lưu thay đổi. Thử lại sau.');
                    setBusy(false);
                    return false;
                }
            }

            async function add(event: SubmitEvent) {
                event.preventDefault();
                const form = event.currentTarget as HTMLFormElement;
                const title = String(new FormData(form).get('title') ?? '').trim();
                // Chỉ xóa ô nhập khi thêm thành công; lỗi thì giữ nguyên để người dùng gửi lại.
                if (title && await change('POST', 'api.todos.store', {}, { title })) form.reset();
            }



        this.__ctrl__.setUserDefinedConfig({
            mounted,
            unmounted,
            change,
            add
        });

        this.__ctrl__.setup({
            superView: null,
            subscribe: true,
            fetch: null,
            data: __data__,
            viewId: __VIEW_ID__,
            path: __VIEW_PATH__,
            scripts: [],
            styles: [],
            resources: [],
            commitConstructorData: function(this: ViewConfigThis) {
                // Then update states from data
                update$items(todos);
                update$count(total);
                update$done(completed);
                update$error('');
                update$busy(false);
                // Finally lock state updates
                lockUpdateRealState();
            },
            updateVariableData: function(this: ViewConfigThis, data: any) {
                // Update all variables first
                for (const key in data) {
                    if (data.hasOwnProperty(key)) {
                        // Call updateVariableItemData directly from config
                        if (typeof this.config.updateVariableItemData === 'function') {
                            this.config.updateVariableItemData.call(this, key, data[key]);
                        }
                    }
                }
                // Re-derive CHỈ state phụ thuộc data — state literal của instance KHÔNG reset
                if (data.hasOwnProperty('todos')) { update$items(todos); }
                if (data.hasOwnProperty('total')) { update$count(total); }
                if (data.hasOwnProperty('completed')) { update$done(completed); }
                // Finally lock state updates
                lockUpdateRealState();
            },
            updateVariableItemData: function(this: ViewConfigThis, key: string, value: any) {
                (this.data ??= {})[key] = value;
                if (typeof __UPDATE_DATA_TRAIT__[key] === "function") {
                    __UPDATE_DATA_TRAIT__[key](value);
                }
            },
            prerender: function() {
                let parentElement = this.parentElement;
                let parentReactive = null;
                return this.wrapper((parentElement) => [
                    this.html('pr-div-1', 'div', parentElement, { classes: [{ type: 'static', value: 'data-preloader' }], attributes: [{ name: 'ref', value: __VIEW_ID__ }, { name: 'data-view-name', value: __VIEW_PATH__ }] }, (parentElement) => [
                        this.text(this.__text ? this.__text('loading') : 'Loading...')
                    ])
                ]);
                },
            render: function () {
            let parentElement = this.parentElement;
            let parentReactive = null;
            const __sc1 = { classes: [{ type: 'static', value: "label" }] };
            const __sc2 = { attrs: { "role": { type: 'static', value: "status" } } };
            const __sc3 = { attrs: { "for": { type: 'static', value: "title" } } };
            const __sc4 = { classes: [{ type: 'static', value: "composer" }] };
            const __sc5 = { attrs: { "id": { type: 'static', value: "title" }, "name": { type: 'static', value: "title" }, "placeholder": { type: 'static', value: "Ví dụ: Đọc tài liệu Saola" }, "required": { type: 'static', value: true }, "maxlength": { type: 'static', value: "255" } } };
            const __sc6 = { attrs: { "id": { type: 'static', value: "storage-error" }, "role": { type: 'static', value: "alert" } } };
            const __sc7 = { attrs: { "aria-label": { type: 'static', value: "Danh sách công việc" } } };
            return this.wrapper((parentElement: any) => [
            this.text('  '),
            this.html(`e1`, "main", parentElement, {}, (parentElement: any) => [
                this.text('\n'),
                this.text('    '),
                this.html(`e11`, "header", parentElement, {}, (parentElement: any) => [
                    this.text('\n'),
                    this.text('      '),
                    this.html(`e111`, "p", parentElement,
                        __sc1,
                        (parentElement: any) => [
                        this.text('CÔNG VIỆC CÁ NHÂN')
                        ]),
                    this.text('\n'),
                    this.text('      '),
                    this.html(`e112`, "h1", parentElement, {}, (parentElement: any) => [
                        this.text('Việc cần làm')
                    ]),
                    this.text('\n'),
                    this.text('      '),
                    this.html(`e113`, "p", parentElement,
                        __sc2,
                        (parentElement: any) => [
                        this.output(`e113o1`, parentElement, true, ["done"], (parentElement: any) => done),
                        this.text('/'),
                        this.output(`e113o2`, parentElement, true, ["count"], (parentElement: any) => count),
                        this.text(' đã xong')
                        ]),
                    this.text('\n'),
                    this.text('    ')
                ]),
                this.text('\n'),
                this.text('    '),
                this.html(`e12`, "form", parentElement,
                    { attrs: { "id": { type: 'static', value: "todo-form" } }, events: { submit: [{"handler":"add","params":[(event: any) => event]}] } },
                    (parentElement: any) => [
                    this.text('\n'),
                    this.text('      '),
                    this.html(`e121`, "label", parentElement,
                        __sc3,
                        (parentElement: any) => [
                        this.text('Việc mới')
                        ]),
                    this.text('\n'),
                    this.text('      '),
                    this.html(`e122`, "div", parentElement,
                        __sc4,
                        (parentElement: any) => [
                        this.text('\n'),
                        this.text('        '),
                        this.html(`e1221`, "input", parentElement, __sc5),
                        this.text('\n'),
                        this.text('        '),
                        this.html(`e1222`, "button", parentElement,
                            { attrs: { "type": { type: 'static', value: "submit" } }, props: { "disabled": { type: 'binding', factory: () => busy, stateKeys: ["busy"] } } },
                            (parentElement: any) => [
                            this.text('Thêm')
                            ]),
                        this.text('\n'),
                        this.text('      ')
                        ]),
                    this.text('\n'),
                    this.text('    ')
                    ]),
                this.text('\n'),
                this.text('    '),
                this.reactive(`e1r1`, "if", parentReactive, parentElement, ["error"], (parentReactive: any, parentElement: any) => {
                    const reactiveContents = [];
                    if (error) {
                        reactiveContents.push(
                        this.html(`e1r1k11`, "p", parentElement,
                            __sc6,
                            (parentElement: any) => [
                            this.output(`e1r1k11o1`, parentElement, true, ["error"], (parentElement: any) => error)
                            ]),
                        this.text('\n')
                        );
                    }
                    return reactiveContents;
                }),
                this.text('    '),
                this.reactive(`e1r2`, "if", parentReactive, parentElement, ["count"], (parentReactive: any, parentElement: any) => {
                    const reactiveContents = [];
                    if (count == 0) {
                        reactiveContents.push(
                        this.html(`e1r2k11`, "p", parentElement, {}, (parentElement: any) => [
                            this.text('Chưa có việc nào.')
                        ]),
                        this.text('\n')
                        );
                    }
                    return reactiveContents;
                }),
                this.text('    '),
                this.html(`e13`, "ul", parentElement,
                    __sc7,
                    (parentElement: any) => [
                    this.text('\n'),
                    this.text('      '),
                    this.reactive(`e13l1`, "foreach", parentReactive, parentElement, ["items"], (parentReactive: any, parentElement: any) => {
                        return this.__foreach(items, (item: any, __loopKey: any, __loopIndex: any, __loop: any, __loopIdentity: any) => [
                            this.html(`e13l11-${item.id}`, "li", parentElement, {}, (parentElement: any) => [
                                this.text('\n'),
                                this.text('        '),
                                this.html(`e13l111-${item.id}`, "button", parentElement,
                                    { attrs: { "type": { type: 'static', value: "button" }, "aria-pressed": { type: 'binding', value: item.done ? 'true' : 'false', factory: () => item.done ? 'true' : 'false', stateKeys: [] } }, props: { "disabled": { type: 'binding', factory: () => busy, stateKeys: ["busy"] } }, events: { click: [{"handler":"change","params":['PATCH','api.todos.update',(event: any) => ({id: item.id}),(event: any) => ({done: !item.done})]}] } },
                                    (parentElement: any) => [
                                    this.output(`e13l111o1-${item.id}`, parentElement, true, [], (parentElement: any) => item.title)
                                    ]),
                                this.text('\n'),
                                this.text('        '),
                                this.html(`e13l112-${item.id}`, "button", parentElement,
                                    { attrs: { "type": { type: 'static', value: "button" }, "aria-label": { type: 'binding', value: `Xóa ${item.title}`, factory: () => `Xóa ${item.title}`, stateKeys: [] } }, props: { "disabled": { type: 'binding', factory: () => busy, stateKeys: ["busy"] } }, events: { click: [{"handler":"change","params":['DELETE','api.todos.destroy',(event: any) => ({id: item.id})]}] } },
                                    (parentElement: any) => [
                                    this.text('Xóa')
                                    ]),
                                this.text('\n'),
                                this.text('      ')
                            ]),
                            this.text('\n')
                        ], (item: any) => item.id, true, "main-1-ul-3-foreach-1", 1, [])
                    }),
                    this.text('    ')
                    ]),
                this.text('\n'),
                this.text('  ')
            ]),
            this.text('\n')
            ]);
            }
        });

    }
}

// Export factory function
export function ViewFactory(__data__ = {}, systemData = {}): ViewView {
    return new ViewView(__data__, systemData);
}
export default ViewFactory;
