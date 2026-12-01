
# ChatCreationEventPublic


## Properties

Name | Type
------------ | -------------
`created_at` | Date
`entity_id` | string
`entity_key` | string
`id` | string
`kind` | string
`model` | string
`project_id` | string
`provider` | string
`summary` | string

## Example

```typescript
import type { ChatCreationEventPublic } from '@vulyk/client'

// TODO: Update the object below with actual values
const example = {
  "created_at": null,
  "entity_id": null,
  "entity_key": null,
  "id": null,
  "kind": null,
  "model": null,
  "project_id": null,
  "provider": null,
  "summary": null,
} satisfies ChatCreationEventPublic

console.log(example)

// Convert the instance to a JSON string
const exampleJSON: string = JSON.stringify(example)
console.log(exampleJSON)

// Parse the JSON string back to an object
const exampleParsed = JSON.parse(exampleJSON) as ChatCreationEventPublic
console.log(exampleParsed)
```

[[Back to top]](#) [[Back to API list]](../README.md#api-endpoints) [[Back to Model list]](../README.md#models) [[Back to README]](../README.md)


