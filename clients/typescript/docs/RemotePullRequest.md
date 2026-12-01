
# RemotePullRequest


## Properties

Name | Type
------------ | -------------
`head_sha` | string
`html_url` | string
`number` | number
`source_branch` | string
`state` | string
`target_branch` | string
`title` | string
`updated_at` | string

## Example

```typescript
import type { RemotePullRequest } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "head_sha": null,
  "html_url": null,
  "number": null,
  "source_branch": null,
  "state": null,
  "target_branch": null,
  "title": null,
  "updated_at": null,
} satisfies RemotePullRequest

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as RemotePullRequest
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


