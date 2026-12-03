import { Form, Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

type Filter = 'all' | 'active' | 'completed';

interface Todo {
    id: number;
    title: string;
    completed: boolean;
}

interface Props {
    todos: Todo[];
    filters: { filter: Filter };
    remaining: number;
    completed: number;
}

const filterLabels: Record<Filter, string> = {
    all: 'All',
    active: 'Active',
    completed: 'Completed',
};

export default function Index({ todos, filters, remaining, completed }: Props) {
    const { toast } = usePage().flash;

    return (
        <>
            <Head title="Todo" />
            <div className="min-h-screen bg-stone-50 px-4 py-12 text-stone-900">
                <main className="mx-auto flex max-w-xl flex-col gap-6">
                    <header className="flex flex-col gap-1">
                        <h1 className="font-serif text-5xl">Todo</h1>
                        <p className="text-sm text-stone-500">
                            A sample app built with Laravel for Rust, Inertia, and React
                        </p>
                    </header>

                    {typeof toast === 'string' && (
                        <div role="status" className="rounded-md bg-emerald-50 px-4 py-2 text-sm text-emerald-800">
                            {toast}
                        </div>
                    )}

                    <Form action="/todos" method="post" resetOnSuccess options={{ preserveScroll: true }}>
                        {({ errors, processing }) => (
                            <div className="flex flex-col gap-1">
                                <div className="flex gap-2">
                                    <input
                                        name="title"
                                        aria-label="New todo"
                                        placeholder="What needs to be done?"
                                        autoFocus
                                        className="grow rounded-md border border-stone-300 bg-white px-3 py-2 focus:border-red-500 focus:outline-none"
                                    />
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="rounded-md bg-red-600 px-4 py-2 font-medium text-white hover:bg-red-700 disabled:opacity-50"
                                    >
                                        Add
                                    </button>
                                </div>
                                {errors.title && <p className="text-sm text-red-600">{errors.title}</p>}
                            </div>
                        )}
                    </Form>

                    <nav className="flex gap-2 text-sm">
                        {(Object.keys(filterLabels) as Filter[]).map((filter) => (
                            <Link
                                key={filter}
                                href={filter === 'all' ? '/todos' : `/todos?filter=${filter}`}
                                preserveScroll
                                className={
                                    filters.filter === filter
                                        ? 'rounded-full bg-stone-900 px-3 py-1 text-white'
                                        : 'rounded-full px-3 py-1 text-stone-600 hover:bg-stone-200'
                                }
                            >
                                {filterLabels[filter]}
                            </Link>
                        ))}
                    </nav>

                    <ul className="divide-y divide-stone-200 rounded-md border border-stone-200 bg-white">
                        {todos.length === 0 && (
                            <li className="px-4 py-6 text-center text-sm text-stone-500">No todos</li>
                        )}
                        {todos.map((todo) => (
                            <TodoItem key={todo.id} todo={todo} />
                        ))}
                    </ul>

                    <footer className="flex items-center justify-between text-sm text-stone-500">
                        <span>{remaining} left</span>
                        {completed > 0 && (
                            <button
                                type="button"
                                onClick={() => router.delete('/completed-todos', { preserveScroll: true })}
                                className="hover:text-red-600"
                            >
                                Clear completed ({completed})
                            </button>
                        )}
                    </footer>
                </main>
            </div>
        </>
    );
}

function TodoItem({ todo }: { todo: Todo }) {
    const [editing, setEditing] = useState(false);
    const [draft, setDraft] = useState(todo.title);
    const [error, setError] = useState<string>();
    const [saving, setSaving] = useState(false);

    function toggle() {
        router.patch(`/todos/${todo.id}`, { completed: !todo.completed }, { preserveScroll: true });
    }

    function startEditing() {
        setDraft(todo.title);
        setError(undefined);
        setEditing(true);
    }

    function cancel() {
        setError(undefined);
        setEditing(false);
    }

    function save() {
        if (saving) return;

        if (draft.trim() === '' || draft === todo.title) {
            cancel();
            return;
        }

        router.patch(
            `/todos/${todo.id}`,
            { title: draft },
            {
                preserveScroll: true,
                errorBag: 'edit',
                onStart: () => setSaving(true),
                onFinish: () => setSaving(false),
                onSuccess: cancel,
                onError: (errors) => setError(errors.title),
            },
        );
    }

    return (
        <li className="group flex items-center gap-3 px-4 py-3">
            <input
                type="checkbox"
                checked={todo.completed}
                onChange={toggle}
                aria-label={`Complete ${todo.title}`}
                className="size-5 accent-red-600"
            />
            {editing ? (
                <div className="flex grow flex-col gap-1">
                    <input
                        value={draft}
                        autoFocus
                        aria-label="Edit todo"
                        aria-invalid={error !== undefined}
                        onChange={(event) => setDraft(event.currentTarget.value)}
                        onBlur={save}
                        onKeyDown={(event) => {
                            if (event.key === 'Enter') save();
                            if (event.key === 'Escape') cancel();
                        }}
                        className="rounded border border-stone-300 px-2 py-1"
                    />
                    {error && <p className="text-sm text-red-600">{error}</p>}
                </div>
            ) : (
                <span
                    onDoubleClick={startEditing}
                    title="Double-click to edit"
                    className={todo.completed ? 'grow text-stone-400 line-through' : 'grow'}
                >
                    {todo.title}
                </span>
            )}
            <button
                type="button"
                onClick={() => router.delete(`/todos/${todo.id}`, { preserveScroll: true })}
                aria-label={`Delete ${todo.title}`}
                className="text-stone-400 opacity-0 group-hover:opacity-100 hover:text-red-600 focus:opacity-100"
            >
                ✕
            </button>
        </li>
    );
}
