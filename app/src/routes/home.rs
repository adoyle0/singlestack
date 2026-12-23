use leptos::prelude::*;
{% if surreal %}
#[component]
pub fn Todo() -> impl IntoView {
    use crate::api::*;
    use leptos::task::spawn_local;
    use singlestage::*;

    let add_todo = ServerAction::<AddTodo>::new();
    let form_ref = NodeRef::<leptos::html::Form>::new();
    let todo_res = Resource::new(move || !add_todo.pending().get(), |_| get_todos());

    view! {
        <main class="mx-4 w-sm space-y-4">
            <ActionForm
                action=add_todo
                node_ref=form_ref
                on:submit=move |_| {
                    form_ref.get_untracked().unwrap().reset();
                }
            >
                <InputGroup>
                    <Input name="title" placeholder="Add todo..." />
                    <InputGroupAddon align="inline-end">
                        <Button
                            aria_label="Add todo"
                            size="xs"
                            title="Add todo"
                            variant="secondary"
                        >
                            "Submit"
                        </Button>
                    </InputGroupAddon>
                </InputGroup>
            </ActionForm>

            <Separator />

            <Transition fallback=move || {
                view! { <Spinner /> }
            }>
                {move || Suspend::new(async move {
                    let todos = todo_res.await.unwrap_or_default();

                    view! {
                        <ul>
                            <For
                                each=move || todos.to_owned()
                                key=|todo| todo.id.to_owned()
                                let(todo)
                            >
                                <li>
                                    <Button
                                        aria_label="Delete todo"
                                        title="Delete todo"
                                        size="sm"
                                        variant="ghost"
                                        on:click=move |_| {
                                            let id = todo.id.clone();
                                            spawn_local(async move {
                                                if delete_todo(id).await.is_ok() {
                                                    todo_res.refetch()
                                                }
                                            });
                                        }
                                    >
                                        {todo.title}
                                    </Button>
                                </li>
                            </For>
                        </ul>
                    }
                })}
            </Transition>
        </main>
    }
}{% endif %}
#[component]
pub fn Home() -> impl IntoView {
    view! { {% if surreal %}<Todo />{% endif %} }
}
