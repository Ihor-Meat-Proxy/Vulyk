
# UpdateAutomationRepo


## Properties

Name | Type
------------ | -------------
`actions_token` | string
`branch` | string
`ci_workflow_file` | string
`ci_workflow_ref` | string
`name` | string
`poll_interval_minutes` | number
`project_ids` | Array&lt;string&gt;
`provider` | string
`remote_url` | string
`rotate_webhook_secret` | boolean
`subpath` | string
`token` | string

## Example

```typescript
import type { UpdateAutomationRepo } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "actions_token": null,
  "branch": null,
  "ci_workflow_file": null,
  "ci_workflow_ref": null,
  "name": null,
  "poll_interval_minutes": null,
  "project_ids": null,
  "provider": null,
  "remote_url": null,
  "rotate_webhook_secret": null,
  "subpath": null,
  "token": null,
} satisfies UpdateAutomationRepo

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as UpdateAutomationRepo
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


