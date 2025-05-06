const driveState = {
  x: 0.0,
  y: 0.0
};

const dPadState = {
  up: false,
  down: false,
  left: false,
  right: false,
  center: false,
};

document.addEventListener('DOMContentLoaded', () => {
  const buttons = document.querySelectorAll('.d-pad-button');

  for (button of buttons) {
    button.addEventListener('touchstart', (e) => {
      e.preventDefault();
      const direction = e.srcElement.getAttribute('data-direction');
      dPadState[direction] = true;
      handleDriveEvent();
    });

    //button.addEventListener('mousedown', (e) => {
    //  e.preventDefault();
    //  const direction = e.srcElement.getAttribute('data-direction');
    //  dPadState[direction] = true;
    //  handleDriveEvent();
    //});

    button.addEventListener('touchend', (e) => {
      e.preventDefault();
      const direction = e.srcElement.getAttribute('data-direction');
      dPadState[direction] = false;
      handleDriveEvent();
    });

    //button.addEventListener('mouseup', (e) => {
    //  e.preventDefault();
    //  const direction = e.srcElement.getAttribute('data-direction');
    //  dPadState[direction] = false;
    //  handleDriveEvent();
    //});
  }
});

const handleDriveEvent = (eventDirection) => {
  updateDriveState();
  requestDriveState();
}

const setDPadButtonEnable = (direction) => {
  dPadState[direction] = true;
  console.log(dPadState);
}

const setDPadButtonDisable = (direction) => {
  dPadState[direction] = false;
  console.log(dPadState);
}

const updateDriveState = () => {
  if (dPadState.left) {
    driveState.x = -1.0;
  } else if (dPadState.right) {
    driveState.x = 1.0;
  } else {
    driveState.x = 0.0;
  }

  if (dPadState.up) {
    driveState.y = 1.0;
  } else {
    driveState.y = 0.0;
  }

  if (dPadState.center) {
    driveState.x = 0.0;
    driveState.y = 0.0;
  }
}

const requestDriveState = () => {
  const options = {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json'
    },
    body: JSON.stringify(driveState)
  };

  fetch('/api/drive', options)
    .then(res => {
      if (!res.ok) {
        throw new Error('Bad response');
      }
    })
    .catch(error => {
      console.error(`Bad response on drive request: ${error}`);
    });
}
