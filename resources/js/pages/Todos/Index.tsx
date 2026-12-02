import { Form, router } from '@inertiajs/react';
import { useState } from 'react';

interface Todo {
    id: number;
    title: string;
    completed: boolean;
}

interface Props {
    todos: Todo[];
}

export default function Index({ todos }: Props) {
    return (
        <main className="mx-auto max-w-xl p-8">
            <h1 className="mb-6 text-xl font-semibold">TODO一覧</h1>

            <Form action="/todos" method="post" resetOnSuccess options={{ preserveScroll: true }} className="mb-6">
                {({ errors, processing }) => (
                    <>
                        <div className="flex gap-2">
                            <input
                                type="text"
                                name="title"
                                placeholder="やることを入力"
                                className="flex-1 rounded border px-3 py-2"
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-gray-900 px-4 py-2 text-white disabled:opacity-50"
                            >
                                追加
                            </button>
                        </div>
                        {errors.title && <p className="mt-1 text-sm text-red-600">{errors.title}</p>}
                    </>
                )}
            </Form>

            {todos.length === 0 ? (
                <p className="text-gray-500">TODOはまだありません。</p>
            ) : (
                <ul className="divide-y rounded border">
                    {todos.map((todo) => (
                        <TodoItem key={todo.id} todo={todo} />
                    ))}
                </ul>
            )}
        </main>
    );
}

function TodoItem({ todo }: { todo: Todo }) {
    const [editing, setEditing] = useState(false);
    const [title, setTitle] = useState(todo.title);
    const [error, setError] = useState<string | null>(null);

    function toggle() {
        router.patch(`/todos/${todo.id}`, { completed: !todo.completed }, { preserveScroll: true });
    }

    function save() {
        router.patch(
            `/todos/${todo.id}`,
            { title },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setEditing(false);
                    setError(null);
                },
                onError: (errors) => setError(errors.title ?? null),
            },
        );
    }

    function cancel() {
        setTitle(todo.title);
        setEditing(false);
        setError(null);
    }

    function destroy() {
        if (confirm(`「${todo.title}」を削除しますか？`)) {
            router.delete(`/todos/${todo.id}`, { preserveScroll: true });
        }
    }

    return (
        <li className="flex flex-col gap-1 px-4 py-3">
            <div className="flex items-center gap-3">
                <input type="checkbox" checked={todo.completed} onChange={toggle} aria-label="完了" />

                {editing ? (
                    <input
                        type="text"
                        value={title}
                        onChange={(event) => setTitle(event.target.value)}
                        onKeyDown={(event) => event.key === 'Enter' && save()}
                        autoFocus
                        className="flex-1 rounded border px-2 py-1"
                    />
                ) : (
                    <span className={`flex-1 ${todo.completed ? 'text-gray-400 line-through' : ''}`}>{todo.title}</span>
                )}

                <div className="flex gap-2 text-sm">
                    {editing ? (
                        <>
                            <button type="button" onClick={save} className="underline">
                                保存
                            </button>
                            <button type="button" onClick={cancel} className="text-gray-500 underline">
                                取消
                            </button>
                        </>
                    ) : (
                        <>
                            <button type="button" onClick={() => setEditing(true)} className="underline">
                                編集
                            </button>
                            <button type="button" onClick={destroy} className="text-red-600 underline">
                                削除
                            </button>
                        </>
                    )}
                </div>
            </div>
            {error && <p className="text-sm text-red-600">{error}</p>}
        </li>
    );
}