use field_service_balance_guard::{run_order, DispatchStatus, InfraiClient, WorkOrder};

fn block_on<F: std::future::Future>(future: F) -> F::Output {
    use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};
    fn noop(_: *const ()) {}
    fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }
    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, noop, noop, noop);
    let waker = unsafe { Waker::from_raw(RawWaker::new(std::ptr::null(), &VTABLE)) };
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

fn main() {
    let client = match InfraiClient::from_env() {
        Ok(value) => value,
        Err(error) => {
            eprintln!("setup error: {:?}", error);
            return;
        }
    };
    let order = WorkOrder {
        id: "WO-1042".into(),
        photo_count: 3,
        technician_note: Some("Return visit requested".into()),
        dispatch: DispatchStatus::Queued,
    };
    if let Err(error) = block_on(client.configure_autorecharge(5.0, 25.0)) {
        eprintln!("service error: {:?}", error);
        return;
    }
    match block_on(run_order(&client, &order, 12.0)) {
        Ok(status) => println!("{}: {:?}, {} photos", order.id, status, order.photo_count),
        Err(error) => eprintln!("service error: {:?}", error),
    }
}
